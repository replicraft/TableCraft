# Native CRUD, queries and Access parity

Scope accounting, updated 10 November 2026. This records the user's expanded target,
the inspected implementation and the remaining work; it is not a compatibility
announcement or a record of newly passing native tests.

## Target and completion rules

Access 97–2019 is the target baseline: Jet 3 (Access 97), Jet 4 and ACE 12, 14,
15 and 16 are first-class targets for full native database, table, column and row
CRUD and Access query support. Access 97 writes are explicitly included; current
Jet 3 header recognition supplies neither reading nor writing. This supersedes the earlier
policy of expanding older formats only when they help ACE 16. ACE 16 remains the
modern application reference. Features must follow each target's actual
capabilities: older formats must not receive incompatible newer field types.
ACE 15 is an application compatibility target, not an invented file-header code.
Use actual stored layouts and Access-2013-produced evidence.

SQLite, native projects, Python and CRDT work remain paused. VBA execution remains
deferred to the standalone `vba-rs` direction; preserving existing modules and
detecting dependencies remain required. Access table data macros are in scope.
These deferrals do not establish full Access application parity.

Track completion per operation **and** profile, with separate engine, adapter,
runtime, CLI, GUI, recovery, platform and native Access evidence. A recognized
header, accepted SQL AST, disabled mock command, independent-reader result or
passing refusal is not a completed positive operation. Existing resource ceilings
are not permanent substitutes for general support. Bounded memory and cancellation
remain requirements even when supported database sizes grow.

## Current native CRUD matrix

All cells describe current implementation, not the requested final state.

| Operation | Jet 4 | ACE 12 | ACE 14 | ACE 15 | ACE 16 |
| --- | --- | --- | --- | --- | --- |
| Read catalog, schema and rows | Bounded | Bounded, including qualified complex reads | Ordinary reads; advanced qualification incomplete | Actual stored-layout coverage; application evidence incomplete | Broad bounded implementation |
| Create a database | Missing creator | Missing | Missing | Missing | Bounded scalar creator |
| Add a table | Missing | Missing | Missing | Missing | Qualified bounded creation ledgers |
| Rename a saved table | Missing | Missing | Missing | Missing | Restricted single-table, Name AutoCorrect OFF profile; retained Int32 index saves/recovery and headless workflow checked |
| Drop a saved table | Missing | Missing | Missing | Missing | Qualified empty-table DROP with original-intent recovery and normal GUI/MCP save/reopen; no storage reclamation |
| Add a saved column | Missing | Missing | Missing | Missing | Qualified retained ADD across twelve scalar kinds through typed defaults, consuming review and V3 recovery; broader properties and imported sources remain unqualified |
| Rename a saved column | Missing | Missing | Missing | Missing | Qualified retained ASCII rename across twelve scalar kinds, with exact properties/values, original-intent recovery and normal GUI/MCP workflows; joined definitions and broader sources remain unqualified |
| Alter a saved column | Missing | Missing | Missing | Missing | General saved type/property alteration and row migration remain unimplemented |
| Drop a saved column | Missing | Missing | Missing | Missing | Qualified retained last-active deletion across twelve scalar kinds, original-intent recovery and GUI/MCP workflows; non-tail deletion and joined definitions remain unqualified |
| Update rows | Restricted fixed non-NULL Int32 copy route | No normal writer admission | No normal writer admission | No independently qualified normal writer | Many qualified carrier/index/allocation profiles |
| Insert/delete rows | No equivalent normal routes established | Missing normal routes | Missing normal routes | Missing normal routes | Qualified normal routes; restrictions remain |
| Recoverable writes | Existing Jet 4 update integration | No CRUD-specific qualification | No CRUD-specific qualification | No CRUD-specific qualification | Original-intent journal/recovery for admitted actions |

The existing ACE16 creator and normal row services now have one combined normal
GUI acceptance journey: create a Number table with a generated primary ID, insert
two records, reopen, make a non-no-op companion-cell change, delete a record,
reopen and insert again. The new ID continues past the deleted value, and a fresh
host reads the expected final rows. This qualifies that headless application
journey under existing admission, not broader native writer profiles or Windows
Access interoperability. See [database creation](../ui/DATABASE_CREATION.md#created-file-row-lifecycle).

Jet 3 currently recognizes headers only. Native catalog/row/text/index decoding,
creation, all writes and their recovery/query qualification remain unimplemented.
The existing matrix above describes Jet 4/ACE evidence, not Jet 3 coverage.

Current normal ACE writes admit unencoded subversion-zero ACE 2016/2019 layouts.
Broadening that format match alone would not supply older-profile writers.
Encrypted reads and encryption-copy transformations do not supply encrypted
in-place CRUD. Unsaved Design fields can be added, renamed, changed and removed;
this is declaration authoring before creation, not saved-column alteration.

The actual mutation owners are
[`MutationPlan`](../../crates/backends/tablecraft-access/src/editing/offline/plan.rs),
the [ACE mutation profile](../../crates/engines/tablecraft-ace/src/table/mutation/ace_profile.rs)
and the [runtime save contracts](../application/RUNTIME.md).
Read qualifications remain in [native reading](../access/NATIVE_READING.md);
writer qualifications remain in [native writes](../access/writes/NATIVE_WRITES.md).

## Remaining native implementation

| Workstream | Work that still needs implementation or broader qualification |
| --- | --- |
| Profile coverage | Original Jet 3/4 and ACE 12/14/15/16 fixture inventories; actual version/features/encryption provenance; positive and negative write/recovery evidence for each family. |
| Database lifecycle | Creators for the other targets, full supported declarations, database options, encrypted writes and explicit safe file lifecycle. Removing a database file is a host operation with document/resource ownership, not SQL DROP DATABASE. |
| Saved table lifecycle | Broaden restricted rename to ordinary creator/indexed/multiple-table layouts and Name AutoCorrect behavior; implement DROP with dependency handling, identity preservation and allocation retirement. |
| Saved column lifecycle | Broaden typed saved-field ADD beyond its qualified retained sources and type-default policy. Broaden qualified typed rename to joined definitions and imported sources, extend tail DROP to non-tail deletion, and implement saved type/property alteration, row migration and dependency updates. Preserve field numbers/null masks/variable offsets, native history and unknown metadata. |
| Rows and storage | General scalar and supported advanced-field CRUD, all admitted key families/combinations, DATA/INDEX/LVAL growth and contraction, allocation-map growth, page reuse and reclamation. Remove fitting-only/short-ledger restrictions through real storage work. |
| Design chronology | Qualify and implement Access-compatible `TableDef.LastUpdated`/Modified and native catalog timestamp behavior for schema mutations, including CREATE INDEX. Current catalog-byte preservation and Jackcess comparisons do not establish this [timestamp parity](../access/indexes/NORMAL_INDEX_CANDIDATES.md#design-timestamp-parity-gap); recovery must retain a captured time rather than rerun a clock. |
| Defaults and identity | Omitted versus NULL versus supplied values, complete supported defaults, Increment/Random generation, reseeding/history and composition with constraints/indexes/allocation. |
| Constraints and relationships | Required/AZL, field/record validation, primary/unique indexes, foreign keys, relationships, cascades and supported NULL/text comparison behavior. Author and preserve their native declarations. |
| Required events | Complete applicable Before/After table-data-macro behavior, ordering and rollback. Current bounded positive BeforeChange support is not general event execution. Never silently skip required programs. |
| Transactions and collaboration | Multi-operation transactions, atomic action queries, user transaction semantics, conflict detection, Access-compatible shared-file locking and mixed-client coordination; retain original-intent recovery and terminal resource ownership. |
| Preservation | Keep VBA, forms/reports, queries, macros, linked-table metadata and unknown payloads intact through unrelated edits; distinguish preservation from executing or editing those objects. |

The first [persisted table rename](../access/writes/TABLE_RENAME.md) slice now has
native catalog mutation, original intent, fresh reconstruction, recovery, runtime
review and a connected Navigation Pane workflow. The retained single-Int32
user-index route has a separate V2 intent, and a sealed creator V3 source admits
qualified creator images after explicit Name AutoCorrect OFF. Missing settings
never imply ON or OFF. The [explicit settings service](../access/writes/DATABASE_OPTIONS.md)
now connects File Options with accepted scoped offscreen review and supports
fitted OFF after qualified empty Number/Short Text histories through a distinct
`TCDO0002` request. Actual catalog-column map ownership selects one source proof;
no old decoder/source failure is retried. The
[composition record](../../tests/results/schema/field-history-options-workflows-2026-11-09.json)
passes 991 unique selected checks. This remains an 11-page, existing-page-10 fitted
profile: the observed N12 free space qualifies and N13 does not. Subsequent
ADD on that field-history OFF source now has a separate fitted TCAC6 service and
normal headless GUI save/reopen checks. ASCII field rename has separate same-width
and existing-capacity fitted native profiles, sharing a distinct
native/adapter/runtime service and connected Datasheet/Design proposal, close
and full-witness publication flow. Normal-host headless acceptance now passes;
22 source-free panel renders are separate evidence with all images directly reviewed. See the
[service record](../../tests/results/schema/field-schema-services-2026-11-09.json).
The current-metadata field rename source now checks actual ownership, roles,
OFF settings and dependencies rather than requiring initial-history replay.
Repeated growth/shrink/regrowth and another rename after row deletion pass
normal GUI/MCP review/save/reopen with complete independent images. The earlier
dense populated INSERT-replay profile remains a separate legacy language.
The original eleven-page current-storage source remains a separate language.
Qualified retained typed rename and tail deletion now cover twelve scalar kinds
through their own source proofs; arbitrary imported layouts and joined
definitions remain unqualified. See [field rename](../access/writes/FIELD_RENAME.md)
and [field deletion](../access/writes/FIELD_DROP.md).
The original creator-OFF→table-rename route retains its separate boundary. Broader
table/column rename and other lifecycle operations remain work. Neither
parser nodes nor a “created by TableCraft” flag confer mutation authority.

The normal saved-table gallery and [Design blank Name/Type row](../ui/DATABASE_CREATION.md#saved-design-blank-row-addition)
now stage [twelve ordinary scalar kinds](../access/writes/ADD_COLUMN.md) through
shared validated declarations and source-bound native reviews. Number Field Size,
Decimal precision/scale and Text UTF-16 width/compression reuse initial Design
owners. Historical records remain byte-exact: newly absent Boolean reads False,
other kinds NULL; fresh omitted insertion separately uses stored type defaults.
Pending proposals have no native field identity. Explicit Save and the complete
image witness publish the actual schema before Design selects its new field.
Retained admission proves declarations, properties, program/dependency absence
and actual fitting storage. One-page TDEF and existing-property-page placement
remain explicit schema boundaries, not general native field-count restrictions.

Qualified [saved-field rename](../ui/FIELD_RENAME.md) and last-active
[field deletion](../ui/FIELD_DROP.md) retain their own source, confirmation,
recovery and survivor-write checks. Type/property alteration, joined-definition
DDL, non-tail deletion and general imported schema workflows remain work.
Unsaved Design authoring remains separate.

## Queries: current capability and missing work

SQL View supports qualified retrieval and reviewed local actions. The
[runtime query path](../../crates/application/tablecraft-runtime/src/query.rs)
uses the shared executor for qualified SELECT, UNION and TRANSFORM/crosstab
queries. Native saved retrieval queries also have inspection/execution routes.
The [visual designer](../ui/QUERY_DESIGN.md) supports a narrower SELECT subset.
GUI Run now reviews and executes qualified local UPDATE, DELETE, single-record
INSERT VALUES and SELECT append through the shared save owner. Broader action
contexts and DDL remain unsupported. [Existing saved-query SQL edits](../application/SAVED_QUERY_EDITING.md)
now persist qualified local SELECT projection/WHERE expression changes through
consuming runtime review, original-intent recovery and complete-image checked
reopening. Target identity, sources, aliases, fragment membership/order and other
native fields remain protected. [New-query Save and authored Save As](../application/SAVED_QUERY_EDITING.md#new-query-save-and-save-as--13-november-2026)
connect the separate ACE 16 constant and one-local-table direct-field/wildcard
creation profiles, including checked initialization of missing query storage.
The [local workflow checkpoint](../../tests/results/queries/querydef-local-select-workflows-2026-11-14.json)
records actual SQL/QBE saves, full-image reopen, Run and stored-copy lifecycle.
Earlier constant-query records retain their own scope. Wildcards remain dynamic stored
projections. The [MCP creation consumer](../interfaces/MCP.md#querydef-creation-and-stored-copies)
now uses the same Runtime reviews/save actor and guarded reopen. General creation/
Save As, QueryDef rename/delete, broader query shapes/compiled payloads and older
native write profiles remain unfinished. Query results buffer under caller-selected
work, row and byte allowances; table-browser paging does not provide paged query results.

Qualified bare attachment/history projections now retain one typed child-recordset
cell per parent, including matching wildcards. Query-owned read-only contents bind
the issued result and actual published tab; output ordinals do not grant native
parent or edit authority. Stored history stays separate from current Memo and
attachment FileData remains uninspected in the metadata view. Generic row-recordset
GUI contents and broader whole-recordset operators remain unfinished. See the
[runtime contract](../application/RUNTIME.md#query-owned-collection-contents).

The parser already models much more syntax than hosts can execute. Separate
neutral mutation planners and qualified native/CLI actions exist, but their
closed expression/target profiles do not establish general action SQL.
See [parser scope](../query/SQL_PARSER.md),
[retrieval execution](../query/QUERY_EXECUTION.md) and
[remaining read/query gaps](../../tests/reports/queries/READ_QUERY_P0_GAPS.md).

| Query workstream | Required completion |
| --- | --- |
| Runtime context | Shared runtime scratch/saved execution now supplies a lazy local clock, per-Run Basic random state, unsecured session metadata and English reference messages. Numeric/date/week/code-page/casing and omitted-year policies still need explicit host contracts; native timing/RNG/session semantics remain unqualified. |
| Parameters and sources | Declared scratch and saved parameters now use shared runtime execution and staged GUI prompts. Remaining work includes native implicit-parameter discovery, broader named-query parameter scope, and deliberate linked/external/collection source bindings with permission/namespace ownership. Stored paths must not open targets implicitly. |
| Retrieval semantics | Full supported joins/subqueries, grouping/HAVING/TOP, UNION and pivot behavior, declared types, Variant/coercion/NULL/Error semantics, sort orders/LCIDs and database policy precedence. Finish the documented partial profiles rather than adding unrelated modern SQL. |
| Action queries | [Fresh native UPDATE requalification and retained-session staging](../access/writes/REVIEWED_UPDATES.md) now exist, with independent query/native review-planning and native/proof requalification APIs. The runtime consumes qualified local UPDATE reviews through its save worker with explicit persistence allowances and stored field comparison policies; GUI declared-parameter prompts, Yes/No warning, confirmed save and fresh SQL-tab reopen now consume that route. [Sealed DELETE qualification](../access/writes/REVIEWED_DELETES.md) now supplies typed/policy-aware selection, runtime review/save and shared GUI confirmation through fresh offline staging. [Reviewed INSERT VALUES and SELECT append](../access/writes/REVIEWED_INSERTS.md) now use typed prompts, an Append confirmation with the actual inserted count (including zero or multiple records) and a distinct runtime/save capability. SELECT stages the complete original read before one native batch finish under shared allowances; native source gates remain unchanged. UPDATE, DELETE and INSERT retain distinct consuming native capabilities and original intents; accepted saves never replay SQL, parameters or captured clock providers. Complete broader reviewed UPDATE, append/INSERT and DELETE, their remaining parameter/expression contexts, assignments, qualified join/subquery targets, affected counts, warnings, validation, atomicity and recovery. Reuse the same native services as datasheet edits. |
| Make-table and DDL | SELECT INTO/make-table and CREATE/ALTER/DROP TABLE/INDEX through real native schema/index owners, including dependencies and source-preserving failure. |
| Query definitions | [New-query Save/Save As and ordinary expression Save](../application/SAVED_QUERY_EDITING.md) have native/Runtime/GUI routes within separate constant-creation, one-local-table direct-field/wildcard creation and expression-replacement profiles. Actual SQL/QBE and stored-copy workflows have local qualification; earlier constant-query evidence retains its stated scope. MCP creation/copy uses the same reviewed Runtime route with separate protocol qualification. The [clause-bearing constructor](../access/queries/NATIVE_QUERY_CREATION.md#clause-bearing-select-candidate) now has independent native/SQL readback qualification; complete its original/recovery and normal host Save route. Broaden source/body/physical-layout support and finish general Save As, existing-definition replacement, rename/delete, property/parameter/dependency changes, CREATE/DROP VIEW and supported PROCEDURE/parameterized saved-action/retrieval persistence. Readable or editable scratch SQL alone is not a saved QueryDef. |
| Visual query work | Grouping/totals, crosstabs and action-query modes, parameter/property sheets and bounded faithful SQL/Design round trips. SQL-only query kinds must remain SQL-only where Access requires it. |
| Result usability | Cancellable execution, progress, controlled budgets, complete materialization/paging or qualified progressive results, and Access-compatible query updatability/record identity where valid. Never give aggregate/UNION results invented native row handles. |
| Pass-through | Explicit provider connections, credentials/trust and remote execution/result/error contracts. This is part of the full query target, not functionality supplied by the native parser or a mock button. |
| Permissions and application context | WITH OWNERACCESS OPTION is parsed but currently refused by retrieval; implement actual owner-access/security policy rather than ignoring it. Forms/Reports/TempVars references need supplied application bindings. Custom callable contracts or eventual VBA integration must cover dependent queries; the current VBA deferral remains an explicit gap in any unrestricted full-query claim. |
| Built-ins | Complete argument/carrier/coercion, calendar/locale/context and error behavior in the [builtin tracker](../expressions/ACCESS_BUILTINS.md), with native qualification. VBA-only runtime functions remain deferred, not unfinished native SQL work. |

At this audit the builtin tracker has 144 Partial rows, one Full row and 16
Not planned rows. Rows can group aliases; these are not individual function counts
or a percentage-complete estimate. The remaining work is primarily semantic
completion/composition and evidence, not a few missing function names.

Microsoft distinguishes retrieval, action and SQL-specific queries in
[Introduction to queries](https://support.microsoft.com/en-us/access/introduction-to-queries)
and [Run a query](https://support.microsoft.com/en-us/access/run-a-query).
Every action query needs the corresponding warning/confirmation/result workflow,
not an unchecked execution path attached to the read-only Run button.

## A good desktop v0.1.0

The existing [desktop checklist](../releases/DESKTOP_0_1_0_CHECKLIST.md) describes
a bounded preview. It does not already promise full CRUD/query across all five
targets. The expanded compatibility program above is now active; a release must
say exactly which positive operations and profiles it actually completes.
The existing CLI version number is not proof of desktop readiness.

Recommended product milestone: a dependable native table/query workbench, with
database/table/column/row authoring and the corresponding native SQL workflows,
before attempting to ship the forms/report application builder. If v0.1.0 is
advertised as **full CRUD and full query support** for all requested targets,
every corresponding matrix cell and query workstream above is a release gate,
including pass-through. A smaller preview can ship with explicit exclusions, but
must not close this target or call its exclusions full support.

Beyond the implementation work, release accounting still includes:

- A frozen supported-operation/profile matrix, known limitations and desktop
  release notes matching the built artifact; visible refusal for unavailable
  operations rather than silent omission or discarded data.
- Real-file end-to-end journeys over registered original MDB/ACCDB inputs, not
  only generated fixtures: browse, parameters, queries, edits, schema changes,
  save/reopen, cancellation, corruption and recovery, with source/output hashes.
- Connected preservation, constraint, macro, encryption, stale-revision and
  failure tests for every advertised write path. Read success does not qualify writes.
- Native parameter-discovery and broader named/external source workflows beyond
  the connected declared scratch/saved prompts. Existing stale scope, Cancel,
  retained-memory and previous-result protections must compose with them.
- Usable save/dirty-record/undo workflows, source-bound confirmations and errors,
  keyboard/focus/clipboard/IME/accessibility, large-data responsiveness,
  persistent Options, light/dark themes and all eight sectioned Fluent catalogs.
- Desktop CI builds and complete artifacts, dependency/font notices, native
  icons/metadata, minimum OS/runtime-library qualification, signing/notarization
  policy and verified install/update/uninstall behavior. Existing archive tooling
  and CLI release CI are separate evidence; desktop publishing is not wired yet.
- Working installed file-open receivers before registering MDB/ACCDB handlers;
  cold/running-app opens, Unicode paths, encrypted/error inputs and coexistence.
- Execution on every claimed Windows/macOS/Linux architecture and filesystem;
  native Access open/edit/save comparisons and physical durability qualification
  for the claims they support. Headless/cross-compilation evidence remains distinct.

Native graphical checks remain suspended until the user resumes them. That does
not block implementation/headless progress or turn unrun platform checks into
passing evidence. Preserve the user's desktop packaging working files.

## Access application parity after the data workbench

| Area | Remaining product scope |
| --- | --- |
| Forms | Decode/preserve native bodies; layout and controls, designers, properties, binding, validation, focus/navigation, subforms, events and faithful imported layouts. Current Form metadata is not a working form renderer/designer. |
| Reports | Native sections, grouping, calculations, page layout, pagination, preview, printing/export, designers and report wizards. |
| Macros and startup | Native UI/embedded macros, non-VBA application actions, event dispatch, startup/options and custom Ribbon behavior, distinct from table data macros. |
| External Data | Native links and credentials, provider capabilities, import/export formats and saved tasks, connection management, relinking and corresponding wizards. CLI TSV output already exists; broad interchange does not. |
| Database tools | Relationship design, indexes/property sheets, analysis/dependency tools, compact/repair, maintenance and migration/split workflows with native preservation. |
| Security and distribution | Trust and execution policy, legacy security where applicable, credential handling, ACCDC signature verification, templates/packages, runtime/compiled application behavior and deployment. Encryption alone is not security parity. |
| Multi-user operation | Native Access shared-file locking, concurrent changes, conflicts, recovery and mixed-client behavior. This is not the paused native-project CRDT work. |
| Legacy Jet 4 replication | Identify/preserve replica metadata and qualify replica writes, synchronization and conflict behavior separately from ordinary shared-file locking. Native MDB replication is not the paused native-project CRDT feature. |
| VBA applications | Preserve and detect now; execution, VBA-specific DAO/ADO, editor/debugger and COM/Windows integration remain deferred. Full application parity cannot be claimed while these required application behaviors are absent. |
| Complete UI | Finish contextual commands, native defaults/restrictions, wizards, property editing, shortcuts and dialogs from actual Access references, with cross-platform accessibility and performance. |

## What “better than LibreOffice Base” must mean

Base already documents [tables/queries/forms/reports](https://help.libreoffice.org/latest/en-US/text/sdatabase/main.html),
[form authoring](https://help.libreoffice.org/latest/en-US/text/shared/guide/data_forms.html),
[report authoring](https://help.libreoffice.org/latest/en-US/text/shared/guide/data_reports.html)
and [interchange](https://help.libreoffice.org/latest/en-US/text/shared/guide/data_im_export.html).
TableCraft does not currently establish overall feature, reliability or performance
superiority over it.

Microsoft's [format comparison](https://support.microsoft.com/en-us/access/which-access-file-format-should-i-use)
distinguishes legacy MDB replication and user-level/workgroup security from
ACCDB. Full Jet 4 scope must account for them rather than applying newer-format
assumptions or treating a replication GUID field as replica-system support.

The differentiation target is faithful native MDB/ACCDB work across platforms:
open without a conversion detour, retain application objects, reproduce Access
SQL/validation and familiar workflows, and save files Access can continue using.
Prove that advantage with the same original corpus and tasks in Access, Base and
TableCraft: successful reads/edits/reopens, retained objects/bytes, query values and
types, failure/recovery outcomes, task completion, latency, memory, accessibility
and installation. Record versions/platforms and all failures; appearance and
synthetic benchmark wins alone do not establish product superiority.

## Delivery order and acceptance

The user set the following project order on 8 November 2026:

1. Complete the accepted library refactors and measured experiments. Prefer real
   reductions in custom ownership/FFI or measured workload improvements; a library
   that weakens native guarantees is not an automatic adoption. Keep the pending
   persisted-rename work intact while this first phase is completed.
2. Complete the native read/write/query program below, including its per-profile,
   preservation, constraint, recovery and host acceptance. Current positive slices
   do not close the full target.
3. Audit implementation ownership and dependencies again against the working
   code. Extract or add a crate only for a real useful boundary; do not generate
   the prospective crate chart as empty packages. Revisit library opportunities
   with the completed workloads and measured bottlenecks.
4. Implement `tablecraft-web` using the same presentation and application services.
   Keep browser-only dependencies, entropy, scheduling, file and platform adapters
   behind browser target/features. Desktop inherits changes only where they are
   beneficial to both hosts. Browser storage must have an explicit contract,
   without claiming native file-lock/journal guarantees from compilation alone.
5. Localize web and desktop together through the accepted nine-language Fluent
   direction: English fallback, German, Spanish, Russian, Brazilian Portuguese,
   Korean, Japanese, Simplified Chinese and experimental Hindi. Use root
   `localizations/` catalogs with automatically discovered sections, cached literal
   lookups, shared locale selection and catalog/variable/glyph/layout checks.
   Selawik remains the primary face with Noto fallbacks. The detailed private
   localization instructions remain private; implementation and public operating
   documentation follow in this phase, not ahead of the browser host.

The initial accepted library phase is complete: generated Windows IO bindings
and standard flushes, whole-owned immutable snapshot sharing, and adaptive
parallel streaming across the implemented native encryption codecs. The initial
page measurements and later end-to-end measurements remain separate evidence. Wrapper candidates that do not replace current
security/durability contracts were not added. See the
[implementation record](../IMPLEMENTATION.md#native-library-refactors--8-november-2026)
and [measurements](../../tests/reports/general/NATIVE_LIBRARY_REFACTORS.md). This is not an exhaustive
claim that no further library refactor is possible; phase 3 deliberately repeats
the review against completed native workloads.

SQLite, native projects and VBA execution remain deferred throughout this order.
The native backend delivery sequence is:

1. Establish the per-profile operation/fixture ledger and repair shared GUI query
   context/parameters. Keep existing read/write regressions intact.
2. Build shared reviewed action-query dispatch and native persisted schema services,
   starting with table rename; carry older-profile row writers and creators as
   parallel workstreams rather than waiting for ACE 16 to become perfect.
3. Complete allocation/index/LVAL lifecycle and behavior composition so CRUD
   works beyond the current narrow layouts. Bring every requested profile through
   the same operation acceptance, with its actual format-specific behavior.
4. Finish native SQL/QueryDef persistence, GUI action/DDL results and QBE modes;
   close retrieval/builtin semantic gaps and result paging/ownership.
5. Close the release gates for the declared v0.1.0 scope; then expand the forms,
   reports, automation, external-data and application-parity workstreams.

For each delivered operation: independently specify before/after inputs; prepare
without writing; exercise success/cancel/refusal/stale input; verify native data,
schema and identities plus the opaque complement; cold-recover original intents;
reopen in a fresh host; run the actual GUI/CLI path; record per-profile and platform
evidence. Preserve native Access qualification separately until it is executed.
Progress means closing these operation/profile/host acceptance cells, not adding
test lines, parser variants or optimistic support labels.
