# Application sessions and tasks

## Complete-definition relational Save

Normal `ReviewQuerySql` retains the expression-only route first. Other qualified
constant/local SELECT/UPDATE/DELETE and direct-local relational SELECT changes
construct one TCQR4 plan from the complete observed original and proposed model.
Native readback must match the complete proposed statement and actual selected
query ID. Metadata-only eligibility captures no DATE; actual review captures it
once. Fresh exclusive staging uses separate native/proof pools and the existing
worker, query-only receipt, issued AFTER witness and acknowledged guarded reopen.
No candidate, protocol JSON or old-plan failure grants another route.

Actual Desktop/MCP workflows, no-create refusal and correction-specific tests
are recorded in the [Save checkpoint](../../tests/results/queries/relational-query-save-workflows-2026-11-24.json).
Named/external serializers and older/indexed native writes remain separate work.

## Reviewed QueryDef creation and authored Save As

Qualified direct-local relational SELECTs use the distinct TCQC6 plan through the
same consuming review, stage, terminal save and guarded reopen flow. Actual source
occurrences and projected native fields survive complete fresh reconstruction;
the candidate image API cannot become normal save authority. See the
[relational creation checkpoint](../../tests/results/queries/relational-query-creation-workflows-2026-11-24.json)
for actual Desktop/MCP workflows and feature-specific checks. Existing-definition
relational replacement uses its separately qualified TCQR4 service below.

`ReviewQueryCreation` accepts the exact document/text revision, optional actual
saved-query source identity and authored SQL. `ReviewStoredQueryCopy` instead
reconstructs the stored definition; a dirty editor must never use it as Save As.
The authored SQL is an immutable `Arc<String>` shared with the command/response,
while the mutable UI draft remains separately owned. Review checks document
revision, readable-source eligibility and any saved source identity before supplied
syntax. Native construction performs its own complete admission and retains the
once-captured clock value for creation metadata. Save, recovery and reopen neither resample it nor execute SQL.

A separate `ReviewedQueryCreation` capability and `QueryCreatedReopen` witness
retain the native original and complete AFTER. `SaveWorker::start_query_creation`
acquires the actual offline source and stages the same checked TCQC/V3 operation.
Created receipts have no row/schema effects. `OpenQueryCreated` verifies complete
expected bytes and the actual new query identity before publishing a fresh catalog.
When native construction initializes missing MSysQueries, the witness additionally
retains its nominal storage effect and compact prior-table facts, without copying
or retaining another full BEFORE image. Reopen checks actual system identity/TDEF,
flags/parent/storage and complete ordered prior membership. Desktop forwards only
that verified technical delta; it does not reinterpret it as a user schema receipt.
Source changes, cancellation and retained-resource outcomes stay explicit.

Desktop maps scratch SQL, current checked QBE Build and dirty saved SQL Save As
onto this one authored service. Shared UI keeps exact editor/close associations;
Runtime contains no egui or dialog state. Existing TCQE saved-expression reviews
retain their separate original/journal languages. The
[native creation contract](../access/queries/NATIVE_QUERY_CREATION.md) retains
separate Constant, Local and clause-bearing Select plans for qualified unencoded
ACE 16 sources. Wider Select preserves declared parameters, computed projections,
criteria, grouping/HAVING, sorting and typed Return/uniqueness facts over one
qualified local table. Wildcards remain dynamic native projections. Runtime
consumes the actual selected plan/stage and exact TCQC1–6 recovery family,
without placeholder constant fields or decoder fallback. Joins/derived/external
sources, other bodies and older profiles retain their explicit refusals. The
separate indexed-system source is Constant-only; its protected native tables do
not qualify wider serializers. Missing system storage retains its distinct native
initializer and exact publication witness.

Qualified existing-query Save uses `ReviewQuerySql` and the same consuming worker.
Genuine SELECT expression edits keep their route; complete source-free signed-LONG
SELECT, local SELECT, UPDATE and DELETE definitions use the TCQR3 native plan.
Complete source requalification and full-image guarded reopen precede publication
of the existing identity. The injected clock is sampled once for a selected TCQR
review; recovery does not resample it. Saved Design and SQL View share this service.
The [MCP consumer](../interfaces/MCP.md#querydef-creation-and-stored-copies) retains
its own actual tool/permission coverage; no new tool is implied by this paragraph.

Shared UI compares exact typed models for Design changes independently of request
freshness, and distinguishes current SQL/results ownership from an older hidden
model. Nonempty scratch SQL closes through actual naming/creation; saved SQL View
keeps its original/proposed expression-edit or SELECT-replacement route. Exact close cancellation cannot authorize a
later unrelated save. The Results view carries current SQL/Design ownership
separately from the provenance of cached rows. After Created publication, Desktop
requests real ordinary SQL-edit eligibility through `InspectQuerySqlDraft`. Shared
UI retains its canonical stored observation for source comparison while preserving
authored original/proposed text, epoch and Design; it does not infer native write
eligibility from formatting or the receipt. Successful ordinary replacement retires
the observation and obtains a fresh one for the persisted definition.

The [GUI lifecycle record](../../tests/results/queries/querydef-gui-lifecycle-2026-11-13.json)
separates current UI/Desktop checks from explicitly reused native/adapter/Runtime
and feature scopes at their captured sources. Historical service results remain
separate evidence; broader serializers and per-profile qualification remain open.

`tablecraft-runtime` owns the desktop's working native read session, command
execution and background worker. It has no egui/eframe dependency. The desktop
owns native windows and dialogs, forwards commands and moves owned results into
the shared UI's presentation types. Engine interpretation stays in ACE, Access
adapts it, and query evaluation stays in the query libraries.

## Captured read-query resource options

`Command::Query`, `RunQuery` and `RunSavedQuery` capture a validated, immutable
`QueryRunOptions` value for that invocation. Inspection remains inert and does not
execute a query or consume its eventual run allowance. Issued SQL and saved-query
targets retain their existing document/revision checks before supplied inputs are
processed. Action-query reviews and write/save allowances are unchanged.

The options separate snapshot fetch granularity from cumulative native, query,
comparison and presentation resource pools. Defaults impose no extra product
quota: counters use their representation bounds, and individual snapshots use
unsigned 32-bit row ordinals. Fetch batches remain 256 rows. Materialization grows
only for actual source rows; it never reserves the maximum row count up front.
Parameter conversion and final result publication share the run's presentation
pool. Buffered failures publish no partial result.

Hosts can select explicit positive quotas through `QueryPoolLimits::new` and
`QueryRunOptions::with_limits`. Native/query pools carry row allowances;
comparison/presentation pools do not. Valid requests retain their exact selected
allowances. Budgets remain cumulative accounting,
not a resident-memory guarantee. Cancellation, source/format validation, checked
arithmetic and fallible allocation remain required. Batch limits do not become
database row-count limits, and there is no automatic retry after exhaustion.

Native initialization, classified native-source limits during execution and
presentation failures expose `Error::ReadQueryLimit` with their actual pool and
original `LimitError`. Backend-neutral `QueryError::SourceFailure` also preserves
payload-free I/O kinds, invalid/truncated data, busy resources, invalid requests/
cursor state, constraints, source structural ceilings and allocation failures.
Runtime retains those non-limit categories through `Error::Query`; it does not
retry or replace a source. Unclassified providers can still return the legacy
opaque source failure. Comparison/evaluator limits without pool provenance keep
their original diagnosis rather than a guessed pool. Rejected configurations
perform no I/O.

## Stored collection members in read queries

Direct and inspected read-query commands enable the existing collection-aware
native source. Explicit attachment metadata members such as `Files.FileName` and
`Files.FileFlags`, qualified multivalue `.Value` members and stored-history
members use the same checked adapter contracts as CLI collection queries.
Binding remains metadata-only; execution retains complete child snapshots and
separate native/query/comparison/presentation budgets.

Named members produce ordinary scalar result cells. NULL, present empty Text and
an empty parent's NULL extension retain their existing distinctions and parent/child
alignment. Results retain `source_revision: None`: a query row ordinal is never a
native parent identity or permission to edit a collection. Qualified bare attachment/history
projections and matching wildcards retain one structured child recordset per
parent; bare multivalue scalar publication remains refused. A failed Run does not
replace an earlier successful result.

Explicit `FileData` references return exact stored Binary envelopes, including
opaque unknown/empty wrappers. No attachment decoder, file extraction or content
execution is enabled. See [stored FileData](../access/collections/STORED_ATTACHMENT_DATA.md).
Collection metadata selects attachment and history inspectors from their distinct
qualified native profiles. Qualified ACE 2010 multivalue sources retain their
readers; an unsupported attachment declaration does not prevent selecting
unrelated scalar fields. Attachment members remain unavailable on that profile.
Errors from selected inspectors, including corrupt mappings, still propagate.

## Fresh blank database creation

The optional `ace16-create` feature exposes `CreationRequest::blank`,
`CreationWorker` and owned terminal creation reports independently of
`offline-edit`. The desktop explicitly enables both features. ACE owns bounded
serialization; Access adapts it through `CreationDestination::capture`,
`prepare_blank` and `publish`. Runtime supplies one cumulative native allowance
and cooperative cancellation across those three phases. The result is an
unencrypted ACE 16 database with zero user tables, columns and rows, serialized
from its own system catalog and maps rather than a copied template.

Creation uses a separate nonreplaceable worker. `start` consumes an explicit
destination request, refuses another operation while work or an unacknowledged
report remains, and allocates its report owner before filesystem publication.
Repeated `poll` calls retain the same terminal report; `acknowledge` requires its
exact operation ID. A rejected start returns the unconsumed request. Dropping the
worker is not publication cancellation or final-file cleanup; hosts retain it
until terminal acknowledgement.

Reports distinguish capture, construction and publication failures while owning
the original typed cause. Publication facts preserve not-published (including
possible staging residue), uncertain visibility, published-but-unconfirmed and
published-with-cleanup-failure outcomes. A cancellation request does not imply
rollback or absence of a file. Neither a failure nor cancellation authorizes an
automatic retry or deletion of a visible/uncertain destination.

Required publication uses the Unix implementation on macOS and Linux and a
separate local-NTFS write-through handle-relative rename on Windows. Receipts
expose `guarantee()`; Windows does not claim a separately synced parent directory.
Unsupported locations refuse without a weaker fallback. Actual Windows filesystem
execution remains unverified. Existing files are never overwritten. See [fresh construction and publication](../access/writes/FRESH_DATABASE_CREATION.md).

`Command::OpenCreated` accepts only a successful retained report. It constructs
the expected deterministic blank image and compares it with the bytes obtained
by normal bounded file capture before `Source` qualification. A changed capture
is refused; there is no ordinary path-open fallback. This content check does not
attest physical file identity or revalidate the publication's parent identity.
The read worker retains its usual generation checks. Failure to open the created
file does not erase the host's successful publication receipt.

Five feature-local runtime creation checks cover retained operation/report
ownership, publication and guarded reopen behavior. The corresponding shared UI
and desktop checks remain headless. Independent Jackcess reading qualifies only
the observed generated structure; native Access open/save remains unqualified.
The desktop starts a shared source-free `Table1` draft only after this successful
guarded open. That draft has no runtime native table/row authority; its schema
requires the separate reviewed persistence operation below. Its raw pending record
uses the distinct reviewed insertion continuation below. See [database creation](../ui/DATABASE_CREATION.md).

## Reviewed table-creation schema save

The shared UI can retain one raw pending record alongside an unsaved schema.
Its handoff is presentation-owned: original field identities, schema/record
revisions, omitted/NULL/value intent and hidden raw text remain separate from
native values and handles. Runtime continues to receive the existing schema
review command, then a fresh BeginInsert/ReviewInsert after guarded reopening.
These are two distinct saves; schema commitment never implies a stored record.
The UI seeds only an exact current native insertion draft, and the existing
consuming row review/save still determines native admission. Desktop routes
those services and retains requested transitions across their acknowledgments;
it parses no record input and constructs no generated defaults.

Opening a document reports separate `table_creation_available` and
`table_design_available` facts alongside its exact
`document_revision`. With creation and offline editing enabled on a supported
host, runtime captures an internal `First` or `Added` profile from the immutable
source. `First` requires the complete canonical blank. Otherwise `Added` checks
the actual append-table source profile through the engine's bounded qualification.
The caller receives advisory booleans, not a profile selector or native action
capability. Unlike the canonical-blank comparison, append availability captures a
native image and checks existing user rows and primary membership under the same
read operation's budgets. It neither builds a proposed table nor runs active
content, opens a draft, holds a write lease or writes the file.

The original generated-only append lineage admits one through eighteen existing
local user tables: `7 + 3n` pages, `7 + n` catalog records and `20 + 3n`
inline map records for `n` tables. Each original table's single DATA page and
checked Int32 primary root retain their original physical roles. Repeated sources
require ordinary in-row scalar storage without extended flags; unsupported
Memo/OLE LVAL, complex and extended Date/Time schemas refuse. Original opaque
property data and unused gaps remain bytes to preserve. Other object/layout,
indirect-map and ownership profiles remain unavailable.

The largest admitted append produces nineteen tables and 64 pages, at the current
base-zero inline/global FREE-map bitmap boundary. This is an implementation
profile, not an Access format limit; further bitmap/catalog growth remains work.
A readable source at that boundary reports unavailable for another addition.
The mixed-ledger continuation also admits qualified keyless and single manual
Int32/Int64/Currency-primary tables. A keyless target requires two new pages;
a keyed/generated target requires three. The native owner derives all existing
roles from the actual source and independently reports both capacities. Thus a
62-page source can enable fresh Design while leaving Create > Table disabled.
This is still a bounded base-zero append profile, not arbitrary imported DDL.
Proposed names/declarations and append capacity are checked later against the
actual request. An unavailable advisory fact does not classify the database as
corrupt. Structural/profile refusals report false; cancellation, resource
exhaustion, I/O and construction failures remain errors. Read-only sources report
false. The revision-bound fact enables only explicit Create → Table; ordinary and
recovered Open do not themselves create a draft.

With both `offline-edit` and `ace16-create`, the macOS/Linux/Windows host path can
submit `Command::ReviewTableCreation` with a document revision and immutable
`TableDraftSnapshot`. Runtime maps the initial AutoNumber primary ID and explicit
Short Text (1–255 UTF-16 units), Number with an explicit Field Size, Large Integer,
Currency, Yes/No and legacy Date/Time declarations into the native definition.
The immutable snapshot also carries effective capacity, exact optional
Required/AllowZeroLength policies and an explicit default mode. New ordinary
authoring fields start with Required=false; Short Text starts with
AllowZeroLength=true, following the documented UI defaults. Explicit omission
remains available and is never reconstructed as false or true. No system clock,
display format or inferred Number subtype changes these declarations.

Review uses the captured internal profile to qualify exactly the first-table or
append-table operation against the captured original image. Small declarations
select inline construction only after its complete geometry fits positively;
joined definitions or external properties select native construction directly.
A source that requires native storage retains that fact through review. No failed
constructor, planner or decoder is retried as another operation. Document invalidation revokes the
review; Save detects changed file content through complete original-image
comparison. The advisory Open result cannot authorize Save. This admits neither
arbitrary imported-file DDL nor record creation, field alteration or
silent type inference. After each acknowledged Save, a fresh Open qualifies the actual resulting source
before another Create → Table can become available. Retained prior availability
or table count alone cannot enable it.

Retained row insertion, cell updates, opaque-row updates/insertion and deletion
use a source certificate that observes fully represented inline/indirect catalog
property maps. It retains complete allocation, ownership and required-program
checks; it does not authorize editing those maps. Schema certificates and mutable
LVAL-map owners keep their distinct admission rules. A described-table workflow
on a retained/MSysDb source now saves its first row, updates through NULL/refill
and deletes it with independent whole-image checks and fresh reopening. The
[workflow receipt](../../tests/results/schema/native-field-creation-row-crud-2026-11-10.json)
separates runtime, desktop, native and adapter verification.

Canonical blank and qualified populated-source Open publish the separate
revision-bound `table_design_available` fact. It enables an empty manual Design
draft whenever a supported target can fit; it does not depend on the generated
Create > Table fact. Manual snapshots without a generated field lower through
`FirstTableDefinition::capture_manual_authored`, retaining actual optional key
position and all explicit policies/defaults/Descriptions. Native-only sources
select `capture_manual_native` directly. The captured First or Added
operation reviews the actual target declaration; no source retry or dummy primary
root is used. At keyless-only capacity the existing keyed fact disables the
no-key dialog's Yes choice before adding an ID; No remains available. A manually
selected key still receives a fresh typed capacity refusal at review. The draft,
raw record and correction path remain intact. Actual constraints and complete
BEFORE bytes are rechecked by the consuming SaveWorker and guarded reopen.

Inline manual first-table requests use TCNT6 and yield a real keyless table or
one supported manual numeric primary. Native-count manual declarations use
TCNT7 with their explicit key position or keyless state. A UI Yes decision that
adds a protected Increment ID produces the generated declaration and its
applicable TCNT1–5 or TCNT7 intent. Authoring-view origin does not redefine
native storage.
Pending first-record inputs remain separate, keyed by draft identity; only an
actual generated field requires Omitted. A manual primary does not become a
generated value or suppress the original supplied first field. The actual fresh
insertion draft still checks names, types and generation before adopting inputs.

### Initial-field property lowering

`TableDraftSnapshot` owns the exact applicable field properties and original default
input. Short Text capacity is checked in 1..=255 UTF-16 units. Hidden Text capacity
and AllowZeroLength choices survive editor type switches but do not become
properties of a non-Text snapshot. Required and explicit default choices remain
exact across ordinary type changes; the protected AutoNumber ID refuses all such
property changes. The renderer-neutral builder validates bounds, applicability and
revision changes, without importing core carriers or evaluating expressions.

Runtime lowers `DraftDefaultMode::TypeDefault` to zero in the selected numeric
carrier (Decimal at its declared scale), Boolean false, or an absent
Text/DateTime/GUID default. `Absent` retains absence;
`Null` retains an actual NULL carrier. `Literal` passes the exact raw text through
`scalar_input::parse_declared` with the selected descriptor, then native
`CreateColumn` validation.
Text is literal text, integers and Currency use the shared invariant numeric
syntax, Boolean uses lowercase true/false, and legacy DateTime uses the shared
explicit civil/bit input profile. No SQL parser, VBA evaluator, clock, field lookup
or display-formatted input participates. A text literal `Now()` is quoted text;
a DateTime formula `Now()` is invalid. Unsupported NULL carriers, irreversible
dates, incompatible values and out-of-profile declarations refuse before save
setup rather than silently changing or dropping the default.

The builder/editor's 4,096-byte UTF-8 bound retains input; it does not enlarge the
engine's separate 255-UTF-16-unit constant-expression ceiling or the declared
field capacity. Added surrounding quotes and doubled embedded quotes count toward
that expression limit. Native admission rejects an oversized expression without
truncation or a journal. Required/AllowZeroLength use exact optional Boolean
presence, independently from NULL, an empty string and an omitted record field.

Present Description selects TCNT0005/profile 5. The snapshot and native
declaration retain exact optional text, including present-empty and AutoNumber
descriptions; they do not evaluate that text. Authoring currently bounds each
description to 255 UTF-16 units, independently of aggregate native capacity.
Without Description, wider-target default definitions use TCNT0004/profile 4, including a NULL default
whose target is Byte, Int16, Single, Double, Decimal or GUID. Otherwise explicit
policies use TCNT0003/profile 3. Existing policy-free TCNT0001/profile 1 and
legacy-family default-bearing TCNT0002/profile 2 remain reconstructable under
their original rules; their decoders do not gain wider default carriers or
inferred UI properties.
The saved original intent and rederived native definition carry these properties
through the existing first-table save and recovery path. Subsequent INSERT still
uses its actual captured schema, original field presence and consuming review.
This is working initial-schema authoring, not imported-field alteration, arbitrary
default evaluation, Windows runtime evidence or native Access qualification.

### Number Field Size lowering

`DraftFieldType::Number` retains `DraftNumberSize` independently from pending row
text. Byte, Integer, LongInteger, Single, Double, Decimal and ReplicationId map to
Byte, Int16, Int32, Single, Double, Decimal and Guid carriers respectively. Large
Number remains Int64; the initial generated ID remains an Int32 Increment primary.
Number initially selects LongInteger. Decimal constraints begin at precision 18,
scale 0, bounded by precision 1..=28 and scale 0..=precision. These are explicit
authoring-profile choices, without importing Access application settings.

`scalar_input::parse_declared` uses exact numeric parsing for a Decimal descriptor,
then `rescale_exact` and the actual precision/scale validation. It permits
`1.2`→`1.20` or `1.2300`→`1.23` at scale 2, but rejects `1.234`, coefficient overflow
or a discarded nonzero digit. First-table defaults, insertion and declared edits
use that same path. The field's exact stored scale is separate from Decimal
Places and regional display formatting. A CDec rounding result is not accepted as
a substitute for the original exact input. The typed native Decimal constructor
still requires the exact declared scale and precision; it does not perform this
text-input rescaling itself.

The native default serializer accepts finite Single/Double values through a
bounded scientific formatter and exact bit reparse, including signed zero.
Producer and independent default proof preserve IEEE width. Nonfinite defaults
and generated-row float values refuse rather than acquiring numeric zero. Manual
GUID cells, NULL and qualified no-default omission are admitted ordinary values;
non-NULL GUID stored defaults remain unsupported. A Number/ReplicationId choice
sets no generation flag and supplies neither random GUIDs nor replication.

For the original source family, supplied Byte, Int16, Single, Double, Guid or
Decimal values use the closed TCNA0006/profile 6 omission-preserving intent. Legacy supplied carriers and requests
with only omitted or NULL wider fields retain TCNA0002/profile 2. The selected
intent follows the original carrier payload, not a host permission flag or the
field's display label. Independent reconstruction rereads original source metadata
and retains all existing source/index/constraint and resource admission gates.
Normal source support for these wider ordinary values is not a grant for wider
secondary keys, Random AutoNumber or arbitrary imported schemas. See
[normal Increment insertion](../access/writes/NORMAL_INCREMENTING_AUTONUMBER.md)
and the [initial Number authoring contract](../ui/DATABASE_CREATION.md#number-field-size-and-decimal-declarations).
No native Windows/Access or signed-zero comparison is established by these paths.

The consuming `ReviewedTableCreation` retains the original content, exact owned
native definition and the document's invalidation token. It also exposes an
immutable `CreatedTableReopen` witness containing the proposed complete AFTER bytes,
table identity, expected schema-change kind and original document/draft revisions.
Those bytes are read-only
reopening evidence; the save path never accepts them as a replacement payload.
The witness is issued during review and is not an acknowledged save receipt.

`SaveWorker::start_table_creation` uses the same nonreplaceable retained-resource
owner as row saves. It checks the invalidation token, opens one exclusive target,
requires all reviewed original bytes and reconstructs the native schema operation
against that descriptor using the same captured `First` or `Added` profile.
The adapter retains separate `StagedFirstTable` and `StagedAddTable` capabilities.
TCNT remains canonical-blank initialization; TCAT binds the actual populated
original. TCAT1/profile 1 stays exactly ten pages; TCAT2/profile 2 admits only
thirteen through 61 pages in three-page steps. Both retain the pinned TCNT 1–4
declaration-template grammar.
Description-bearing definitions use separate TCAT3/profile 3 and TCAT4/profile 4
actions for those same respective source partitions, each pinning TCNT5 only.
TCAT5/profile 5 separately carries mixed-ledger additions with closed TCNT1–6
templates, including manual/keyless TCNT6. Its source framing checks two-page
versus three-page target capacity before native reconstruction. The old grammar
and frame ceilings remain unchanged; an outer/profile/template
mismatch refuses instead of retrying another decoder.
The template's canonical header is not the append operation's source binding.
Action dispatch chooses its decoder once, with no retry as another schema or row
action. TCNT7 and TCAT7 use checked V3 same-file resizing, including native
reconstruction and exact original-source/cohort binding. Inline TCNT1–6 and
TCAT1–5 retain their V2 routes; retained TCAT6 keeps its V3 route. Every route
retains recovery, retirement and cleanup.
Cancellation/invalidation participates in bounded native work; neither grants an
implicit rollback, journal deletion or retry. Windows uses the separate
local-NTFS flat-sidecar owner rather than the Unix directory-bundle cleanup
contract; actual Windows execution remains unrun.

Successful receipts retain the selected action as
`SaveSchemaChange::FirstTableCreated { column_count }` or
`SaveSchemaChange::TableAdded { column_count }`, with `None` for both row counts.
The new append fact does not relabel old first-table receipts or make a schema
change into a record insertion. Receipts separately carry optional
`SaveRetirementGuarantee` and `SaveCleanupDisposition` facts mapped from the actual
adapter receipt. Unix removal and Windows retained artifacts remain distinct;
neither is inferred from a native committed outcome. Desktop reports a retained
private recovery journal in each locale and keeps that fact in revision-bound
status after normal refresh or matching schema acknowledgment/reopen.
A different document cannot inherit it. The historical first-table batch recorded
125 passing macOS runtime tests and 81 desktop tests, including receipt/status
handling, plus the focused eight-locale/two-theme retained-journal preview. Its
Windows x64 and ARM64 desktop/service cross-checks were compilation evidence;
actual filesystem execution remained unrun. Those counts do not qualify the
later generic table-creation runtime changes.
Recovery of a committed replacement retains the
schema fact; an original-image rollback does not. Terminal phase, known outcome,
resource state and available recovery/release actions remain independent of
whether the display classification is cancellation, resource exhaustion or a
native refusal. Typed classification preserves those facts through transparent
native/intent/journal error layers.

After an acknowledged matching schema receipt, the desktop explicitly submits
`Command::OpenTableCreated`. Normal bounded capture must equal the complete
witness content before native qualification; mismatch refuses without an ordinary
open fallback. This establishes fresh content, not inode identity or continued
parent-namespace identity. The host checks the request's document/draft identities
and replaces the draft only after successful reopening; a reopen failure does not
erase the acknowledged save. Pending user transitions remain bound to their
original request while save/recovery/reopen completes.

The previously recorded five focused first-table adapter tests remain historical
macOS evidence. The initial AddTable checkpoint recorded seven candidate tests,
three TCAT codec tests and four native journal integration tests. The accepted
repeated-addition follow-up records nineteen engine candidate/advisory checks,
five TCAT checks, six native V2 recovery checks, nineteen offline adapter checks,
149 runtime tests and 111 desktop tests. Strict all-feature library/test lint
passes for the six affected packages. These boundary-specific counts are not
added together as a full-workspace qualification.

The connected headless desktop test creates Table1 with Score=17, invokes the
actual Create → Table command for Table2, refuses a duplicate name without
writing, then accepts the corrected name and completes reviewed same-file schema
Save. Its exact `  Ada  ` input survives reopening and is inserted only by a
separate reviewed record Save. The same interaction creates and populates Table3
and Table4, preserving unsaved SQL text and old rows. A fresh desktop host then
executes SELECTs against all four saved tables and checks their original values.
The current eighteen-source-table ceiling is checked separately; Create → Table
Design remained disabled in that recorded generated-only checkpoint. The later
mixed-ledger capability supersedes that UI restriction without changing the
checkpoint's test claims. This is headless interaction over real local files, not
native-window or Microsoft Access comparison evidence.

Windows x64 and ARM64 runtime/desktop all-target/all-feature compilation checks
pass with their dependencies. They are not native Windows execution or a complete
twenty-package Windows/CLI/SQLite build. Earlier six-architecture audit results
remain their recorded checkpoints and do not substitute for repeated-profile
native execution. Native Access comparison, Windows same-file filesystem-journal
behavior and power-loss qualification remain unrun. See the separate
[first-table](../access/writes/FIRST_TABLE_PERSISTENCE.md) and
[append-table](../access/writes/ADD_TABLE_PERSISTENCE.md) adapter contracts. The
[repeated-fixture independent-reader receipt](../../tests/results/reading/ace16-repeated-table-independent-reader-2026-11-07.json)
records five distinct images across six exported files, retaining both original
rows and empty added-table metadata; it is not insertion, recovery or native
Access save qualification.

## Read-query execution context

Explicit scratch and saved retrieval queries now share one runtime-owned context.
`Worker::new` supplies a lazy local Jiff clock; `Worker::with_query_clock` accepts
a caller-owned expression `Clock` for deterministic hosts and tests. Open,
catalog inspection, saved-query inspection and failed binding do not read it.
Clock expressions read on execution and may obtain fresh readings; unavailable
local timezone/time conversion reports a typed error without substituting UTC.
This does not supply a native write-default clock or execute stored programs.

Each explicit Run owns one sequential `RndState` initialized with its reviewed
default seed, shared by nested/named reads within that run. The next Run resets
it, matching the existing CLI policy. This is not native Access application-session
Randomize/Rnd lifecycle qualification and uses no entropy or process-global RNG.
The same context supplies unsecured `Admin` expression metadata for CurrentUser
and the existing explicit-number English reference error-message catalog. Admin
is not an OS account, MDW authentication or an authorization grant; Error's
omitted-number VBA runtime state remains unavailable. Error text does not follow
the Fluent interface language implicitly.

Database collation and ANSI LIKE mode retain their source-bound policies.
Numeric/date/week/code-page/casing and omitted-year contexts remain explicit:
display preferences and the current clock do not silently select them. Missing
required policies still refuse. Query results retain their existing buffered
budgets and no native edit identity; action SQL and DDL remain separate work.
See [the SQL workspace](../ui/SQL_WORKSPACE.md).

## Session and task ownership

Open validates the native header/file envelope (up to the native 2 GiB bound)
or the supported deployment-container geometry before capturing immutable bytes.
Capture grows fallibly from actual reads, without an invented 64 MiB opening cap
or a reservation for the maximum permitted file size. It closes the original
handle after capture and checks length before and after;
this does not establish a transactional snapshot against same-size concurrent
writes. Close other writers first. Package selection and native password/page
decoding use the existing Access/ACE services. Passwords are consumed into
zeroizing storage, including on failures. Opening a source never executes its
active content or follows stored external paths.

The standard native writer's existing complete-image qualification envelope is
separate from opening. Larger readable sources expose unavailable edit/design
capabilities successfully; they do not become failed read sessions. This read
change does not expand mutation source profiles or establish general large-file
writes. Capture still retains the actual immutable file in memory; it is not a
disk-backed snapshot implementation.

The captured plain source transfers its complete vector into the engine's
[`NativeImageSource`](../access/NATIVE_READING.md#shared-immutable-native-image-ownership).
The browser cursor, original-source witness and native review captures share that
immutable `bytes::Bytes` payload. Each review still charges its full retained
capacity and control allowance, then decodes and qualifies native metadata under
its own cumulative operation budgets. Mutable AFTER candidates remain separate.
The owner accepts only consumed vectors; arbitrary/sliced `Bytes` cannot establish
a whole-image witness. Plain-source sharing does not enable encoded/package edits
or extend a native write profile. Save still captures and checks the real
exclusive target afresh; cached bytes never authorize persistence or recovery.

The worker owns the session and one replaceable pending request and response.
New commands supersede older work through generation cancellation; publication
and host acceptance both reject stale generations. Pending replacement and old
result clearing share the mailbox lock; backend work runs outside it. Dropping a
worker requests cancellation without joining on the GUI thread. A blocking OS
file-open/read call must return before a cooperative cancellation check can run.

Read request admission returns a checked identity or `ReadRequestExhausted`.
Zero is never issued; the maximum integer is reserved solely for cancellation.
Exhaustion does not replace the preceding accepted command or consume another
identity. Cancellation still revokes the final accepted publication, and repeated
requests never wrap or reuse an identity. The desktop reports permanent exhaustion
and requires restarting TableCraft and explicitly reopening the database.

Read and save completion notifications run after publishing the owned result and
outside mailbox locks. A panicking host repaint callback is contained at that
notification boundary: the worker remains available, and a save retains its real
recovery resources until explicit release and acknowledgement. Notification
failure never retries a read or mutation or changes its recorded outcome.

An unexpected native save actor exit is different from a notification failure.
The lifetime channel becomes disconnected after native owners have unwound and
the captured source is invalidated. An accepted Apply, Recover or Release then
retains an exact-ID `Uncertain` report until acknowledgement. Any included previous
outcome or receipt is historical: it grants no current-image, no-write, recovery,
release, original-retry or replacement-reopen authority. Genuine completed results
without a lost retained owner remain genuine. A failed actor accepts no more work.

Desktop acknowledgement handles uncertainty before the normal original/AFTER
branches. Local schema/SQL drafts retain their proposed values, and the source
revision stays blocked for mutation even after dismissal or old read callbacks.
Restart TableCraft and explicitly reopen the source to establish fresh authority;
retained on-disk journals still need the normal diagnosis/recovery workflow.
This protocol does not cover process abort, a double panic during destruction,
or recovery of poisoned internal linked state.

| Command | Owned response and scope |
| --- | --- |
| ReviewTableCreation | Source-bound consuming schema review using the source-captured First/Added profile; no lease is held while presenting it |
| OpenTableCreated | Explicit expected-content capture after an acknowledged matching schema save; no mutation authority from the witness |
| Open | Inert catalog, local-storage facts, format and captured absolute source path; a failed replacement clears the old session |
| Page | One buffered table page with typed scalar/stored-field cells |
| Describe | Field declarations, reader facts and inert field-property observations, without user-record scans |
| InspectCollection | Complete stored children of one revision-bound native parent cell |
| Query | Explicit read-query result over the selected source; no implicit provider opens |
| SortTable | Revision-bound table/field identifiers composed into an owned SELECT/ORDER BY model; complete buffered read-only result under the same query budgets |
| FindNext | Revision-bound native table/field search returning an exact source ordinal, field name and consumed UTF-16 span; no rows are filtered or reordered |
| FilterSelection | Capture an exact native selected value, build complete typed filter membership and return its first checked native page |
| FilterPage | Read a visible page from an issued native view handle, preserving original source ordinals; toggling retains criteria and sort |
| SortView | Order the complete active native membership using strict stored keys, returning a checked editable source map |
| ClearFilter | Drop predicates while retaining the native sort and source binding |
| ReapplyFilter | Explicitly rebind typed filter preferences to a newly opened revision, issuing a fresh map and source handle |

The desktop follows a successful Open with Page for the first non-system local
table, unless restoring an acknowledged save. This is a host workflow, not a
catalog enumeration side effect. Sorting returns no native row handles or source
revision: reordered query positions cannot be used as native edit ordinals.

Describe's reader NULL policy stays separate from its stored Required/default/
validation observations. Unknown field declarations remain visible. Metadata does
not establish whole-table readability or permission to write.

## Read-only Table Design properties

Describe now preflights the actual catalog property carrier, inspects the target's
complete native property map and binds its exact object ID to the table schema.
Those native operations share one cumulative allowance. The same preflight and
binding owner serves ordinary Page reads; it does not open user records or execute
property text.

Each field retains observations for Required, AllowZeroLength, DefaultValue,
ValidationRule, ValidationText, Description and Caption. A missing carrier is
`Uninspected`; a completed field map without a key is `Absent`. These states are
distinct from an explicit false Boolean or empty text. Unknown flags/carriers
are `Unsupported`, rather than fabricated defaults. Qualified Boolean properties
use their one-byte native accessor; a wrong width fails the operation. Text and
Memo declarations with the native DDL flag remain original, inert text.

Field-level scope and original field names govern association. An index property
map with the same name is not a substitute. Descriptor envelopes, each selected
property vector and all copied text consume the descriptor publication budget;
iteration, comparisons and cancellation remain checked. Partial descriptors are
never published after failure.

The stored declarations explain the read-only property sheet. They do not
evaluate defaults or validation, enforce Required, confer edit authority or change
reader nullability. Microsoft's [Required workflow](https://support.microsoft.com/en-us/access/require-a-value-in-a-field),
[default-value guidance](https://support.microsoft.com/en-us/access/set-default-values-for-fields-or-controls)
and [validation guidance](https://support.microsoft.com/en-us/access/restrict-data-input-by-using-validation-rules)
describe the corresponding application behaviors; those behaviors remain separate
from inert inspection. See the [native property contract](../access/schema/NATIVE_PROPERTIES.md)
for type, framing and preservation boundaries.

## Table cells and stored collections

Page uses `NativeBrowser::browse_page` once. Metadata selects ordinary scalar
paging or the existing qualified stored-field profile. Failed reads are not
retried as another profile. Unknown, corrupt or unqualified columns refuse the
operation rather than disappearing from the page or becoming empty collections.
Each 100-row display page requests at most 101 native rows under the same work
budget and cancellation checks. A validated extra row enables Next without being
published; otherwise checked EOF disables Next, including when the final display
page has exactly 100 rows. Failure while reading the lookahead refuses the whole
buffered page. The extra parent and its selected stored fields/collection work
consume the existing native allowances; no limits are raised. If a reader has
not reached checked EOF, Next remains available. Declared row counts do not
substitute for checked traversal.

Each cell owns its display text and explicit reader facts. Shared regional
options, validated `ScalarPresentation` facts and the renderer-neutral formatter
belong to `tablecraft-display`, imported directly by runtime, UI and desktop.
Runtime qualifies native facts; formatting does not authorize native edits or
change invariant edit inputs. Display has no GUI or database dependency.

The cell facts remain explicit:

- Scalar cells carry independent NULL and stored-calculation flags. Literal text
  `NULL` does not acquire NULL semantics from its spelling. Cached NULL results
  retain both flags; no formula evaluates and freshness remains unknown.
- Exact Boolean values carry `Some(true/false)` separately from display text;
  text/numeric lookalikes and expression-only states never acquire that fact.
  `DisplayControl` independently distinguishes uninspected metadata, a verified
  absent declaration, the exact native signed control code and an unsupported
  declaration. It does not supply a guessed field default.
- Multivalue, attachment and stored-history cells carry assigned-key presence and
  a complete member count. An absent key differs from an assigned empty list.
  Duplicate and NULL elements count. An attachment whose FileData is NULL remains
  a member. All typed items must validate before the count is published.
- Current Memo text remains a separate scalar from stored version membership.
  Display does not select a latest version or infer timestamps from ordering.

Parent-page cells contain collection summaries. Explicit child inspection returns
a separate complete scalar table; attachment payload bytes are not included. The underlying stored-field
reader is eager: it validates complete parent/child snapshots and retains encoded
attachments before returning a visible page. This is bounded complete-read
behavior, not lazy expansion or constant memory. No attachment decoder, URL
resolver, file export or external application is invoked by browsing.

The shared UI renders values before compact annotations, retains provenance in
tooltips/accessibility context and copies the complete display text without its
badge. Display strings are not lossless exports, edit carriers or a general native
field-formatting engine. Query Empty/Missing/error states remain explicit display
states; they are not silently converted to stored NULL.

Native Page preflights the actual `MSysObjects` schema for its property carrier,
then inspects present property storage under the same cumulative native budget
that is moved into the browser. A successfully inspected catalog without that
carrier yields `Uninspected`; actual metadata/read/framing/cancellation/limit
errors propagate. Property and page object identities must match. Field names
join only column-scoped groups, and exact DDL-flagged Int16 declarations retain
their original codes. Unknown flags, carriers or widths are `Unsupported` rather
than absent. Presentation work charges the name lookups and cell enrichment.
Query results and explicit child contents remain `Uninspected`: aliases or a
parent collection's settings do not establish native field provenance.

Shared UI shows a read-only checkbox only for a non-NULL typed Boolean with an
explicit native checkbox control (106). Text-box, combo-box and unknown controls
retain the stored display text; absent/uninspected controls remain explicit.
Full-value Copy and cached-result provenance are unchanged. See the
[desktop presentation record](../ui/DESKTOP.md).

## Native Boolean field Format

Native pages now apply the qualified predefined `Yes/No`, `True/False` and
`On/Off` Format names to non-NULL typed Boolean cells with an explicit TextBox
DisplayControl (109). The current English presentation policy supplies `Yes`/
`No`, `True`/`False` and `On`/`Off`; neither database LCID nor ambient OS locale
chooses those labels. Other locale policies remain unimplemented.

The original table identity and column-scoped property group must already be
bound by the page reader. Format requires its native DDL flag and Text carrier.
Missing, unknown or unsupported declarations retain the original display value;
actual property read/framing/cancellation/resource errors still fail the page.
CheckBox (106) retains its read-only checkbox and previous full-value copy text;
combo-box, absent and unknown controls do not gain text-box behavior. NULL stays
NULL, and cached-result provenance remains separate from these display labels.
No formatted string is reparsed into a stored value or replacement input.

The shared UI copies the full resulting display text. Native property bytes and
stored values remain unchanged; queries and explicit collection contents do not
inherit a parent field format. Custom format sections, numeric/date formats and
DecimalPlaces remain outside this Format slice; Caption headers are described below. See Microsoft's
[Yes/No formatting contract](https://support.microsoft.com/en-us/access/format-a-yes-no-data-type).
This is a documented presentation policy with synthetic native-property tests,
not a new Microsoft Access differential or locale-compatibility claim.

## Native Caption headers

Result columns carry an exact `name` separately from an optional native
`caption`. Native page captions use the already object-bound Column property
map, explicit DDL flag and native Text or Memo carrier, under the same publication
budget.
Missing or unsupported declarations leave the caption absent; native metadata
read/framing errors still fail the operation. Explicit empty captions remain
`Some("")` metadata. The current header presentation falls back to the true name
for empty captions until native empty-caption behavior is qualified.

Captions are presentation only. Edit, collection and record navigation targets
retain the original field name, including when captions duplicate another field
name or each other. Query aliases and synthetic collection child headings carry
no inherited native caption. Both column envelopes and allocated name/caption
text count against the output allowance.

## Explicit collection inspection

Each executed Open attempt advances a checked worker-local document revision,
including a failed Open. It identifies the captured immutable session, not an
on-disk file version, durable bookmark or write capability. Opened responses expose
it; native table pages carry `source_revision: Some(revision)`. Query results and
child tables carry None, so they cannot be mistaken for native parent ordinals.

InspectCollection supplies that revision, the original table/column names and
global parent ordinal. The service rejects stale revisions before native reads,
then reuses one-parent `browse_page` and its typed collection items. Missing
parents, missing columns, scalar cells and corrupt children are explicit errors.
This rereads complete qualified collection snapshots under the existing budgets;
it is not a lazy child reader. The requested global offset is applied once.

Multivalue contents retain order, duplicates and NULL elements. Attachment rows
retain the signed stored child ID and nullable name, type, URL, timestamp, flags
and encoded-byte count; absent FileData differs from present encoded bytes of
length zero. No payload is decoded, extracted or opened, and metadata URLs remain
plain text. History retains stored order and signed child identities, with nullable
Memo/time values separate from current Memo text. Timestamp columns distinguish
rounded civil display from exact original DATE bits; an unavailable civil display
is labelled explicitly while the raw value remains present.

The shared UI admits only typed collection cells in the current native page.
An explicit context-menu action or plain Enter opens a loading/result/error modal.
The modal owns keyboard input and keeps the underlying page/query/schema intact.
Replies must match its still-open task ID and full source/parent target; closing,
replacing the source or changing the underlying view prevents late reopening.
Closing an old dialog cannot cancel a newer request. Native decoding and revision
checks stay in runtime; desktop moves DTOs and routes results.

## Query-owned collection contents

Direct, inspected and saved retrieval execution can publish qualified attachment
and stored-history recordsets alongside scalar cells. A summary retains assignment and complete child
count independently: an assigned empty recordset, an unassigned collection and an
outer-joined missing parent remain distinct. A bare projection preserves parent
rows; explicit named members retain their existing child-expansion semantics.
Whole-recordset scalar conversions, ordering and aggregation are not inferred.
The schema declares `Attachments` or `VersionHistory`; summaries and inspector
help follow that kind, never field-name guesses. Generic `Rows` recordsets remain
unavailable in this GUI path. Stored-history members retain source order and
nullable Text/DateTime independently of the visible current Memo scalar.

`Response::Data.query_contents` optionally carries a runtime-issued immutable
result handle. Its sparse output coordinates address query cells, never native
bookmarks. The owner retains checked child snapshots and a small source identity;
it does not retain the database image merely to identify the issuer. Shared
snapshot/schema allocations are counted once using checked cached footprints.
Scalar-only responses have no handle.

`InspectQueryCollection` validates the issuing document revision and result-local
binding, then presents already-owned metadata without native I/O. Desktop retains
the real capability under the actual published object tab and result generation;
UI tokens alone grant no authority. Closed, superseded or mismatched results
cannot open contents. Parked live query tabs retain their own result owners.
Failed runs preserve the prior successful result and its bindings.

The read-only child dialog distinguishes scalar NULL, present empty values and
`Uninspected` members. Attachment FileData remains uninspected in this metadata
view; no payload is decoded, opened or exported. Child results have no native row
identity, edit target or nested inspection capability. This path is separate from
native `InspectCollection` and never uses a query row ordinal as a native parent.

## Reviewed offline cell edits

The optional `offline-edit` feature supplies BeginEdit/ReviewEdit on the read
worker and a separate `SaveWorker`. Desktop enables it. Drafts use exact document
revision/table/column/ordinal targets; they retain no offline lease while the
user types. Runtime converts replacement text to typed values and invokes normal
native planning. [Retained-table cell edits](../access/writes/RETAINED_CELL_UPDATES.md)
now use metadata-selected capture and a separate original-request/V3 source family,
including edits after table replacement and insertion. Native operation limits
remain explicit. SQL is never generated from the input. The shared UI's review
is a display DTO; only the runtime can issue its opaque consuming `ReviewedEdit`.

Retained Byte, Int16, Int64, Single, Double and legacy DateTime targets now use
TCNI21 through those same commands and consuming reviews. The typed input parser
and desktop adapters need no alternate editing logic. Exact native kind/width,
finite floating values, expected state, NULL rules, unindexed/nongenerated flags,
source programs and full-image binding remain enforced. Existing action families
keep their own target restrictions. A completely framed shorter stored row can
materialize a later fixed field while other absent fields stay NULL; a NULL
no-op preserves its complete original frame. Retained GUID and Decimal targets
use the distinct TCNI22 action through the same commands. GUID input keeps exact
identity; Decimal input retains the actual declared precision/scale and refuses
inexact rescaling or overflow before a review can authorize saving. The source's
eligible actions remain a target-selected union: an unsupported GUID or Decimal
does not disable unrelated qualified fields or trigger another action fallback.
DateTimeExtended remains separate edit-qualification work. The
[workflow receipt](../../tests/results/schema/retained-fixed-scalar-workflows-2026-11-10.json)
records actual creation, insertion, LONG control, six-type value/NULL/refill and
independent recovery checks.

Literal clipboard text can seed the same replacement input with `is_null=false`;
review still uses the target field's invariant/ISO syntax and normal native
admission. It does not infer typed NULL from `NULL` or an empty string, recover
clipboard source precision, or parse regional display formatting. An exact match
with this target's initial DATE/Single/Double edit text retains the target's exact
stored carrier, including residual DATE bits and NaN payloads. This unchanged-edit
rule is target preservation, not a lossless typed clipboard transfer. Shared
input conversion has no separate 1 MiB UTF-8 quota; native field/type validation,
checked allocation, cancellation and explicit caller budgets still apply.

The capture is shared through Bytes between the reader and review precondition.
Apply acquires the existing exclusive offline session and compares the complete
physical image before resolving fresh snapshot-local handles and reconstructing
the native plan. Encrypted/package sources remain read-only for this route.
Backend validation, required programs, write profiles and resource controls still
apply. See [offline session ownership](../access/writes/OFFLINE_WRITE_SESSIONS.md).

Save work is nonreplaceable: a newer read generation cannot discard its terminal
outcome. Reports distinguish known commit/rollback facts, retained resources,
recovery eligibility and acknowledged release. Cancellation requests stopping;
it is not a rollback receipt. Recovery/release consume the retained owner through
explicit operations. Busy/stale starts return the unconsumed capability.
Known committed edits are never replayed as recovery attempts.

The host blocks source replacement and window closure while an accepted save
remains unacknowledged. A successful acknowledged save reopens its source and
refreshes only the table/page bound to that exact reopen generation. Failed or
released uncertain outcomes cannot leave the old snapshot masquerading as current.
Incomplete setup offers explicit resource release while preserving any existing
or partial journal entries for diagnosis. Uncertain release still denies retry. The desktop now has an explicit
[reserved active-journal recovery flow](../ui/RECOVERY.md), but no general
restart/recovery browser for other or ambiguous artifacts. Reports
show the current operation outcome separately from the last completed receipt,
including its available row counts. A release failure cannot hide a completed
commit, and a previous receipt cannot be promoted to the current attempt.

The default reserved `.FILENAME.tablecraft-journal` sibling blocks reopening
while present, including a symlink, without following or deleting it. This only
detects that active reserved path. Journal retirement renames bundles, so a crash
after rename can leave an undiscovered retired sibling. Other caller-selected
bundles and path aliases are not a general journal-discovery mechanism. Keep the
explicit offline and outstanding-journal preconditions.
`SaveWorker::start_reserved_recovery(source)` explicitly derives that reserved
path, opens the existing offline owner and calls its checked recovery route; it
never runs as a side effect of Open. It retains terminal reports and actual
resources through the same Recover/Release/Acknowledge protocol as saves. This
is not Access multiuser locking or complete crash-restart discovery.

Normal filesystem editing has macOS/Linux and Windows host paths; other platforms
return an explicit unsupported result. Windows activation uses local NTFS,
write-through retirement and intentionally retained private recovery artifacts.
It does not claim Unix parent-directory barriers or durable artifact deletion;
actual Windows filesystem execution remains unrun. This reviewed-cell workflow is a bounded
offline workflow, not Access autosave, record navigation or query-result
updateability parity.

## Localized input instructions

EditDraft and InsertField publish an inert InputHint tag derived from the actual
schema type. The desktop mirrors that tag exhaustively; the shared UI selects
Fluent instructions in the current language. Original field names remain literal
metadata. These hints neither choose a parser nor grant native write eligibility.

Single, Double, Currency and Decimal instructions explicitly require the invariant
`.` decimal separator. Regional display choices, symbols and translated prose
never become implicit input syntax. Parsing and unchanged DATE/float preservation
continue to use actual schema/native values, independently of the hint tag.

## Reviewed SQL UPDATE actions

Visual UPDATE Run first completes the shared checked Design Build. The exact
submitted draft, authored SQL revision and object/document owner continue through
parameter acquisition into the existing action review and consuming worker.
Prompt Cancel and No do not write. Successful ACK uses an ordinary fresh Open and
restores the actual scratch/saved Design authoring source, including dirty UPDATE
text over an unchanged stored SELECT. It neither reruns the action nor marks that
QueryDef saved. This restoration is distinct from full-AFTER guarded publication
for definition Save. See [the designer contract](../ui/QUERY_DESIGN.md#update-design-and-reviewed-execution).

One platform selection in `editing.rs` chooses
`editing/native/` on macOS, Linux and Windows or
`editing/unsupported/` elsewhere. Each branch keeps its implementation
sliced by feature; common review facts, capability getters and inspected-source
checks remain in the typed `editing/query_update.rs`, `editing/query_delete.rs`
and `editing/query_insert.rs` services. Shared native preparation lives in
`editing/native/query_action.rs`; each operation retains its own sealed
plan. Consumers import the selected implementation owner directly, without
compatibility forwarding modules. Unsupported services retain explicit refusals
and cannot issue native save authority. This consolidates repeated editing guards
without expanding filesystem support. A FreeBSD library compile checks the
unsupported branch; it does not qualify FreeBSD native editing.

With `offline-edit`, `ReviewQueryUpdate` accepts an opaque `InspectedQuery` from
this exact open document and explicit literal `ParameterInput` envelopes. It
rechecks both the private source identity and the document revision before parsing
the immutable SQL. The current local batch UPDATE shape uses the existing native journal editor and original-row query
planner: every SET expression is evaluated before one consuming native finish.
Declared parameters use the shared strict input service before native image
capture or source construction. Envelope checks, typed conversion and review
presentation share one cumulative presentation allowance. Qualified joined UPDATE
uses the query-owned metadata target resolver before capturing the selected
editor, then its explicit target-occurrence planner. Bare SET fields must resolve
uniquely across all logical occurrences; qualified and bare fields must choose
the same occurrence, with no parameter or first-table fallback. Access confirms
an actual physical native table through the same source. Metadata selection scans
no user rows and grants no write capability. Joined UPDATE also accepts the same
closed local EXISTS/IN/NOT IN WHERE reads. The nested predicate sees the original joined frame;
selected writes still use only the chosen occurrence's original handles. Scalar
and quantified SET subqueries, external/derived/grouped/ordered predicate reads
and repeated qualifying target matches remain refused. Local UPDATE with these
predicates uses source-backed two-phase preparation, then the same native batch finish. Both
pair the reader and editor with one immutable original document image and release
native-budget borrows before read callbacks. Syntax selects the route before
binding; a refused planner is never retried through another route. External
targets and unsupported expression contexts remain refused rather than being
substituted or ignored.

A zero-match local UPDATE still consumes backend finish. For actual retained
ordinary unindexed LONG targets, the adapter positively selects TCNI24 from
nonempty named groups with zero row assignments. Full native source/target
qualification and whole-image identity remain required; matched/changed receipts
are both zero. It never substitutes a real row assignment or retries a failed
TCNI17 plan. Other scalar and opaque empty-action profiles remain separately
qualified. Constructive TCNI24 planning currently requires `journal` and
`ace16-create`, matching TCNI17's actual retained source closure. Journal-only
original decoding and typed refusal before effects do not qualify construction.
Criteria LIKE follows the [mutation scalar policy](../query/MUTATION_SCALAR_FUNCTIONS.md):
a known native ANSI-89/ANSI-92 setting selects its grammar. SQL View supplies its
ANSI-89 application default only for observed setting absence; an unknown setting
is not defaulted. LIKE remains refused in stored assignment expressions and
nested action-read projections.

The retained LONG batch route selects TCNI25 for one actual ordinary
unindexed Int32 column with at least two original requests. Zero and singleton
requests retain TCNI24 and TCNI17. All predicates and assignments finish against
the original snapshot before one native finish; a later row error cannot publish
a successful prefix. Nullable, unchanged and NULL-preserving requests retain
native source/constraint/program and original-identity checks.

The same issued review, No/Yes confirmation and consuming SaveWorker stage the
whole source-bound plan once. Fresh exclusive capture explicitly retains the
profile25 source; complete BEFORE and reconstructed AFTER checks precede one V3
journal. SQL is not rerun at save. No preserves source bytes and prior results;
acknowledgment followed by fresh read publication invalidates stale capabilities
without fabricating UPDATE result rows. Matched/changed counts remain distinct,
and the receipt carries no schema change. Existing companion indexes/values,
forwarding and admitted record-growth constraints remain protected.

The [batch and read-workflow checkpoint](../../tests/results/queries/retained-batch-and-read-workflows-2026-11-12.json)
records complete native images/recovery and actual consuming Runtime/Desktop
workflows, including nullable/no-op assignments and same-record Currency/Unicode
preservation. This extension does not admit
other carriers, multiple columns or indexed targets, bypass required programs,
expand source profiles or establish native Windows parity.

The indexed LONG route (TCNI26) selects
one actual ordinary indexed Int32 target for zero, singleton or multiple original
requests before the unindexed TCNI24 empty path. Full stored records, known local
single-LONG indexes and existing-page index fit remain mandatory; metadata alone
does not authorize effects. Coarse capability rescue applies only to all-indexed
tables with an ordinary indexed LONG target. Mixed tables retain their existing
coarse capability checks so sparse/unindexed TCNI24/17/25 eligibility is preserved;
selecting an indexed column still requires full TCNI26 admission.

Its Runtime/Desktop checks use actual CREATE INDEX save/guarded-reopen,
then the existing issued UPDATE review, No/Yes, consuming SaveWorker and complete
AFTER witness. The UPDATE receipt remains data-only: matched original rows and
effective changes are distinct, with no schema change. Empty/no-op outcomes still
retain checked journal state rather than inferring commitment from equal bytes.
Fresh retained capture and exact V3 reconstruction must preserve source identity,
all final keys, protected companions and prior results on refusal. The
[connected checkpoint](../../tests/results/queries/retained-indexed-long-workflows-2026-11-12.json)
records local acceptance, separately from native Windows parity.

For one actual retained ordinary unindexed Byte, Int16, Int64, Single, Double
or legacy DateTime target, zero or multiple requests select descriptor-bearing
TCNI28. The native observer captures the actual kind from the same immutable
image before original construction; neither NULL rows nor an empty selection
supply a type. A singleton remains TCNI21. Currency retains its separate TCNI27
batch/TCNI19 singleton selection. A failed observation or proof is terminal.

The existing UPDATE review, No/Yes, SaveWorker and guarded reopen publish one
complete checked image with actual matched/changed counts and no schema effect.
Typed BIGINT inputs retain exact Int64 carriers independently of Double precision.
Late conversion/overflow errors preserve the complete original source and prior
results. Save and cold recovery reconstruct the retained originals without
reevaluating SQL or parameter expressions.

For at least two retained ordinary unindexed fixed columns, the existing action
service selects TCNI29 from actual snapshot declarations before native planning.
LONG, Currency, Byte, Int16, Int64, Single, Double, legacy DateTime and GUID retain
exact heterogeneous carriers or NULL. The same original row may appear in several
column groups; native reconstruction rewrites its physical record once, and
matched/changed counts count original rows rather than SET fields. All SET
expressions finish against original values before a capability is issued.

The normal review, No/Yes decision, consuming save, acknowledgment and fresh
source Open retain their existing ownership. A late evaluation failure publishes
no successful prefix or save namespace. Authored SQL and parked dirty saved SQL
owners survive the ordinary row-action layout restoration; the action is not
rerun. TCNI29 separately binds complete BEFORE/AFTER bytes through checked V3
recovery. Existing single-column and empty-LONG routes remain distinct. Empty,
unchanged and all-NULL groups still require actual native field/source admission;
Boolean, Decimal, Text/Binary, indexed and multi-table targets gain no new write
capability. Connected acceptance for this extension is authored and pending.

For selected retained fitted UPDATE plans, complete native original encoding
consumes the save allowance before journal namespace setup. Setup receives the
actual paid encoded byte length, checked against the native original's u32
framing. This does not change table, field, record, index or constraint admission.
Cold reopening pays actual intent allocation, reads and digest work before native
original validation and exact BEFORE/AFTER reconstruction. Budget or cancellation
refusal retains the actual source and any associated resources for explicit
release or recovery; no fallback or automatic replay is introduced.

Review returns `QueryUpdateReview` display facts (table, document revision,
matched and effectively changed rows, review identifier) plus a separate opaque
`ReviewedQueryUpdate`. No exclusive native lease or journal is retained while a
host considers confirmation. Plain native sources alone can enter this route;
encrypted/package sources retain the read-only editing boundary. Database text
comparison uses the existing deferred database collation resolver and its
independent comparison allowance. The adapter derives stored text policy identities
from actual native declarations, aligns them to the projected scalar snapshot and
carries them through binding and original-row evaluation. Field policy governs
comparisons involving that field; unknown/conflicting policies refuse through
the existing query contract. No ASCII or system-locale fallback is added.

`SaveWorker::start_query_update` consumes that exact capability through the same
nonreplaceable mailbox as cell edits, insertion and deletion. It checks document
validity, opens the target exclusively and stages the whole sealed query/native
plan against fresh bytes from the retained descriptor. Complete BEFORE equality,
original-intent verification and complete independently rebuilt AFTER/count
checks precede journal creation. SQL is not evaluated again. Source drift retains
the actual session for explicit release, and later failures use the existing
journal recovery/terminal receipt lifecycle. Busy/stale admission returns the
original capability; cancellation requests never fabricate rollback.

Action phases retain separate native/query/reconstruction/persistence pools.
Default work counters add no product quota. Complete BEFORE/AFTER lengths and
framing are still validated before source binding or journal operations. Fresh
proof work uses checked length-derived allowances for complete comparisons and
hashes; these are not added to an already-unbounded default counter.

The existing standard writer image envelope remains a mutation qualification
restriction, separate from the native read-opening envelope. Restart recovery
uses that known writer envelope before trusting journal lengths. Every phase
still enforces an explicitly selected budget and cancellation. Neither an image
size within the writer envelope nor a larger read allowance grants UPDATE
permission or bypasses source/program/constraint/preservation checks.
Matched counts include unchanged assignments; changed counts describe the native
plan. A successful save is followed by an explicit fresh open; the old read
snapshot is not silently relabeled as updated.

Desktop Run now dispatches classified UPDATE to this review service and renders
the shared Yes/No confirmation. It retains the original inspected target and
consuming capability privately; the shared UI owns display facts and exact
SQL/tab/document/edit/publication witnesses. Only explicit Yes starts the same
save worker. Before acceptance, No/Escape releases staging while preserving
prior results. After acceptance, cancellation is request-only and terminal
reports survive view changes until acknowledgment. Successful fresh-open restores
the SQL tab/draft and clears obsolete result snapshots without rerunning UPDATE.
The same shared presentation owner also handles the distinct DELETE and INSERT
services below. Broader action contexts, native QueryDef persistence
and unqualified schema operations remain roadmap work; disabled or unsupported routes never gain authority
by classification.

## Reviewed SQL schema statements

With `offline-edit`, `ReviewSchemaSql` accepts only an issued `InspectedQuery`.
It checks the actual document/source identity before parsing once for review.
`QueryOperation::Schema` describes syntax, not execution permission. Parameter
declarations and unsupported statement shapes cannot issue a save capability;
ordinary `RunQuery` still refuses schema statements. Hosts must explicitly use
the review route and its existing confirmation/save lifecycle.

MCP `review_schema_sql` sends the same issued target to
`ReviewParameterizedSchemaSql`, with explicit typed inputs where required.
Operation-specific responses retain the actual table/field/index capability;
Gallery ADD and directly inspected DROP keep their own gates. Consuming schema
apply requires startup SchemaWrite. Existing save status/cancel/recovery/release,
ACK and full-image guarded reopening remain the only publication lifecycle.
The adapter implements no parser or native write policy. See the
[MCP schema workflow](../interfaces/MCP.md#reviewed-schema-sql-and-indexes).

Qualified `DROP TABLE` delegates to the existing native table-deletion service.
With `ace16-create`, `ALTER TABLE ... DROP COLUMN` resolves the field through the
engine's name policy and native ordinal, then delegates to the existing tail or
non-tail field-deletion proof. Captions and display positions never select the
target. Dependencies, required programs, indexes and preservation checks retain
their native refusals.

With both features, qualified unadorned `ALTER TABLE ... ADD COLUMN` declarations
use the same field-addition review/save/reopen service with a distinct
`FieldAdditionOrigin::SqlUnadorned`. The captured typed declaration retains actual
native Text UTF-16 capacity and Decimal precision/scale. TCAC14 retains absent
Required/AZL/default metadata; no gallery request or policy snapshot is fabricated.
Its source proof protects eligible keyless ordinary tables and existing qualified
LONG indexes/generated primary keys under the retained ownership checks. New and
existing field names remain ASCII-qualified, without a global ASCII restriction
on table names or payloads. Annotations, unsupported kinds and unqualified sources
refuse before save. Historical missing Boolean reads False; other historical
values read NULL. Fresh insert and later edit admission remain separate from
metadata ADD. See [SQL column addition](../access/writes/ADD_COLUMN.md#unadorned-sql-scalar-addition).

Explicit `BINARY(n)` ADD and its VARBINARY/BINARY VARYING/BIT VARYING aliases use
the separate Binary-only TCAC15 original. The actual byte capacity is retained as
`FieldAdditionOrigin::SqlBinary`; no gallery type or default is fabricated.
The current constructive declaration accepts 1..=255 bytes, independently of
broader reader support. The shared source/append/proof protects old records and
metadata, with historical NULLs. The existing consuming review, field-addition
save worker, same-V3 fresh reconstruction and full AFTER guarded reopen remain
mandatory. Exact terminal no-create refusal preserves target and journal resources.

With both features, qualified non-temporary `CREATE TABLE` lowers the actual SQL
declarations into `FirstTableDefinition`, using the same native planning and
consuming save service as table design. It does not fabricate a design draft or
apply gallery defaults. Absent Required and DefaultValue metadata remain absent;
direct `NOT NULL` supplies the explicit Required policy. SQL-created reopen
witnesses return `None` from `draft_revision()`, while design witnesses retain
their actual draft revision.

The constructive declaration profile includes the supported fixed scalar kinds,
explicitly sized Short Text/Binary, and Decimal with explicit precision/scale.
Documented aliases retain their real widths: INTEGER/LONG are 32-bit, SHORT is
16-bit, REAL/SINGLE are Single and FLOAT/DOUBLE are Double. Unsized TEXT denotes
Long Text and is refused rather than converted to Short Text255. Named,
single-column Int32/Int64/Currency primary keys and the existing explicit first
COUNTER-primary construction are supported where native planning qualifies.
Unnamed/composite keys, other constraints, type alteration and compression
remain refused. These are current writer boundaries, not Access language limits.
See Microsoft's [type aliases](https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/equivalent-ansi-sql-data-types).

`DEFAULT` remains unavailable in this SQL View invocation, including literal and
NULL defaults; Microsoft's [provider contract](https://learn.microsoft.com/en-us/office/vba/access/concepts/structured-query-language/modify-a-table-s-design-using-access-sql)
restricts it to OLE DB/ADO. Parsing such syntax grants no provider capability.
Session-lifetime TEMPORARY tables are not mapped to durable native creation.

Reviews return the existing table-creation, field-drop or table-drop consuming
capability. They hold no save lease and change no database bytes. The normal
single save worker freshly reconstructs the selected original request, retains
failures, publishes a terminal receipt and requires acknowledgment and guarded
reopening. Normal desktop SQL Run consumes these issued capabilities through the
same confirmation and guarded publication flow.

### Reviewed CREATE INDEX

With creation and offline editing, an issued schema inspection can review one
ordinary nonunique secondary index over Boolean, Byte, Int16, Int32, Int64,
Currency, Single, Double or legacy Date/Time, in either direction. Boolean retains
its native nonnullable state; other admitted fields retain nullable keys.
The native source qualifies the actual field identity, declaration,
existing indexes, programs, dependencies and ownership. UNIQUE, PRIMARY,
compound keys and explicit NULL-policy clauses remain unsupported. Ordinary
native field0 is distinct from a generated identity field.

`ReviewedIndexCreation` owns the original recoverable plan and an
`IndexCreatedReopen` witness. The same save worker freshly requalifies complete
BEFORE and AFTER images under the exclusive offline owner, then prepares the
original TCIC intent with V3. It never reruns SQL or promotes a candidate into
save authority. Cold and settled recovery preserve that original intent.

`SaveSchemaChange::IndexCreated` carries no matched or changed data-row counts;
`indexed_rows` describes the preserved source population only. Guarded reopen
requires the full expected AFTER image and original target identities before
publication. No releases the review without acquiring a save lease or changing
bytes. Desktop SQL Run and MCP's operation-specific `review_schema_sql` adapt
this shared service. MCP's consuming `apply_index_creation` requires the trusted
SchemaWrite grant and retains the actual index witness through ACK/reopen.

#### Numeric CREATE INDEX

The numeric extension retains the same issued `ReviewedIndexCreation`,
nonreplaceable save worker, schema-only receipt and guarded reopen. Actual Int32
metadata continues to select TCIC0001 or TCIC0002 before planning; ordinary
Boolean, Byte, Int16, Int64, Currency, Single, Double and legacy Date/Time select
TCIC0003 directly. A failed producer is never retried through another language.
Native source, declaration, index namespace, finite IEEE, constraint/program,
capacity and complete-image checks remain authoritative.

The adapter's distinct numeric staging branch reconstructs against the actual
exclusive source with separate cumulative native/proof pools. Terminal exact
TCIC0003 decoding, V3 active recovery and settled confirmation retain its own
typed errors; cancellation and resource failures retain their original class.
The shared warning shows the actual target, name, field, direction and population.
No data-row count or mutation capability is inferred from that display metadata.

The [numeric workflow checkpoint](../../tests/results/indexes/numeric-index-workflows-2026-11-12.json)
records the actual native, adapter, Runtime and headless Desktop checks, including
No/Yes, schema-only receipts, cold recovery and guarded full-image publication.
Text/Binary/Decimal/GUID and extended
Date/Time keys, compound/UNIQUE/PRIMARY/foreign-key creation and broader source
profiles remain unqualified. The existing Int32 name/source policy is unchanged;
the numeric route's index-name namespace is separately restricted. Neither this
extension nor the existing headless host evidence establishes native Windows parity.

### Reviewed DROP INDEX

With creation and offline editing, issued schema SQL can request the qualified
ordinary nonunique single-LONG `DROP INDEX` operation. `ReviewedIndexDrop` owns
its distinct recoverable plan; `IndexDroppedReopen` shares the immutable complete
AFTER allocation and original table/definition/logical/physical identities.
The existing save worker acquires the exclusive owner only after acceptance and
requalifies that source before V3 journal setup. No field-drop capability or
caller-supplied retirement list substitutes for the native operation.

`SaveSchemaChange::IndexDropped` is schema-only: matched/changed row counts are
absent. Direct, cold and settled outcomes retain that classification. Wrong
receipts and uncertain outcomes cannot authorize replacement; acknowledgment and
`Command::OpenIndexDropped` must verify complete AFTER before publication.
The native [removal contract](../access/indexes/INDEX_DROP.md) retains alias,
retirement, source and parity limitations.

### Reviewed SELECT INTO

With creation and offline editing, the same issued `ReviewSchemaSql` service
accepts the qualified direct-local SELECT INTO profile. Source/revision checks
precede parsing; preparation derives physical fields and complete scalar rows
from one immutable native image. Its native comparison resolver uses that image's
actual default and field policies under a separate cumulative pool. WHERE,
DISTINCT, single-table DISTINCTROW and TOP/PERCENT retain the original query
evaluator's NULL, eager-error, rounding and ordered boundary-tie semantics. The
captured source supplies its observed LIKE mode. SQL View supplies its explicit
ANSI-89 default only for absence; an unknown mode remains unset.
The worker supplies the existing statement expression context, including its
clock. Inspection and stale requests do not read it; save/recovery do not rerun
provider expressions. Explicit fixed computed outputs and native wildcard
expansions retain their established declarations, including empty results, without
inheriting generation, keys or defaults. Computed Text/Decimal physical sizes,
NULL-only/Dynamic outputs and broader native source shapes remain unqualified.

Direct-local joined, self-joined, comma-product and unaliased grouped sources now
share one configured native reader and its paid schemas. Logical occurrences stay
distinct, including self joins; field resolution checks every occurrence before
declared-parameter fallback. Complete query staging owns joins, outer NULLs,
GROUP BY, HAVING and aggregate ordering. Direct grouped fields preserve actual
native Text widths and Decimal parameters; aggregate and parameter output types
come from the static query declarations, including empty results. All group and
HAVING work completes before one native publication, so TOP cannot hide a later
aggregate error. Named/derived/external sources and computed Text/Decimal physical
declarations remain separately restricted.

`ReviewParameterizedSchemaSql` uses the same issued inspection for explicitly
declared inputs. Source/revision and operation checks precede input parsing;
shared literal binding validates the complete declaration/input namespace.
Confirmed values, including explicit NULL, affect complete query staging only.
The strict no-input `ReviewSchemaSql` command retains its declaration refusal.
Normal desktop Run forwards its existing typed prompt result into this distinct
command; it adds no SQL parser or editing policy to the desktop host.

The table-creation review owns a distinct populated request. It does not infer an
empty first/appended-table profile or fabricate a Design snapshot. Materialized
values and declarations move into one source-bound native candidate. The reopen
witness shares its already-paid immutable AFTER allocation, while the save worker
freshly reconstructs the same complete request against the actual exclusive
source. Native, complete-image proof and persistence work retain their separate
cumulative budgets. There is one TCPT0001/V3 schema-plus-row save, without query
reevaluation or an intermediate empty-table save.

The review exposes the exact destination, field count and inserted count. Applied
receipts require `matched_rows == None`, the reviewed inserted count in
`changed_rows`, and the exact table-added schema. Zero rows still create schema.
Recovery/confirmation retain count-free facts; guarded reopen still compares the
complete expected image. `CreatedTableReopen::inserted_rows()` returns `Some(n)`
for populated requests and `None` for empty CREATE. SQL origin retains no Design
draft revision. See [make-table contracts](../query/MAKE_TABLE_QUERIES.md).

## Reviewed SQL DELETE actions

With `offline-edit`, `ReviewQueryDelete` accepts the exact issued `InspectedQuery`
and explicit literal parameter inputs. It rechecks private source identity and
document revision before processing inputs or native records. Declarations and
typed values use the same strict parameter service as UPDATE; SQL-looking text
remains literal. Closed local DELETE shape admission and the existing native
writer gates still apply. This is whole-record deletion, separate from clearing
field values with UPDATE and from the single-row browser deletion review.

The Access adapter aligns actual stored-field policies to the original scalar
snapshot and supplies its native resolver to predicate evaluation. Query work
pays complete typed binding, original-row predicates and selected handles; native
work pays capture, schema/alignment and the consuming native finish. Every
predicate must succeed before that finish, including for an empty selection.
Unsupported targets, expressions, comparison policies and required programs fail
explicitly. No source path stored in SQL authorizes an external open or edit.

Qualified explicit single-target DISTINCTROW joined DELETE uses the same
closed local correlated EXISTS/IN/NOT IN WHERE owner. Syntax is checked before
choosing an editor and requesting query source metadata; ON stays scalar and the
original target/provenance checks remain mandatory. Every frame evaluates its
predicate before its original-handle membership step, including repeated or
absent targets. The complete selection is published only after all frames
succeed, so a late error prevents every effect. Empty selection still consumes native finish.
This adds no native DELETE original or broader write profile. See the
[joined predicate contract](../query/JOINED_ACTION_QUERIES.md#joined-delete-where-reads).

Review returns `QueryDeleteReview` facts (table, document revision, matched rows,
deleted roots and review identifier) plus a separate opaque `ReviewedQueryDelete`.
Review retains no exclusive file lease or journal. The shared GUI
`QueryActionReview` wraps its display effect as DELETE, while UPDATE carries its
own effect. The expected operation is captured before review; a wrong-kind reply
cannot replace the current decision. UI facts are not native save authority.

`SaveWorker::start_query_delete` consumes only the DELETE capability through the
same nonreplaceable save owner as other edits. Native save orchestration is
shared in `editing/native/save/apply_query_action.rs`, with distinct typed UPDATE,
DELETE and INSERT plans and staging methods. It checks source validity, opens the target
exclusively and invokes
`stage_reviewed_delete_with_budgets` against that retained descriptor. Fresh
complete BEFORE, original TCND binding, independent normal native reconstruction
and complete AFTER/count equality precede journal setup. Save does not replay
SQL, rebind parameters or recapture a UI ordinal. The existing retained session
owns failures, recovery, release, receipts and terminal acknowledgment. A source
change cannot silently turn into a newly evaluated DELETE.

The phase allowances described for [UPDATE](#reviewed-sql-update-actions) apply
unchanged: query, native review, fresh proof and persistence are distinct finite
pools, and retained/restart recovery uses its explicit finite envelope. Empty
operations retain source/action qualification rather than bypassing admission.
This does not expand native formats, index families, macro/cascade execution,
encrypted editing or package editing.

Desktop Run uses `QueryOperation::Delete`, acquires all confirmed parameters,
then requests this review and shows the shared operation-specific Yes/No warning.
Before acceptance, No/Escape preserves the prior results and original SQL. After
acceptance, cancellation is request-only; actual resource owners and terminal
outcomes survive view changes until acknowledgment. Successful acknowledgment
freshly opens the database, restores the SQL draft/tab and discards obsolete
snapshots without executing DELETE again. Native saved action definitions and
DELETE query-designer mode remain separate unfinished work. See the
[sealed native contract](../access/writes/REVIEWED_DELETES.md) and
[shared scratch workflow](../ui/SQL_WORKSPACE.md#reviewed-local-action-queries).

## Reviewed SQL INSERT actions

With `offline-edit`, `ReviewQueryInsert` accepts the exact issued `InspectedQuery`
and literal `ParameterInput` envelopes. Source identity, document revision, input
limits and declared constraints are checked before native capture. The parsed
body selects a separate single-record VALUES or SELECT-append route; failures do
not retry another shape. Destinations remain local. Multiple VALUES tuples,
external destinations and general action/DDL support are not admitted by
statement classification.

The VALUES route retains its closed expression profile and written evaluation
order. The SELECT route constructs its actual native metadata-only inserter
before retrieval, then uses the original `NativeSource`, database comparison and
LIKE policies and existing read-query providers. Qualified SELECT/UNION shapes,
including their named/schema-discovery contracts, use the
[shared append staging service](../query/INSERT_SELECT.md). This does not grant
new query or native write profiles.

Destination names, duplicate fields and positional mapping bind against actual
native metadata before source scans. Positional appends must supply every exposed
field. Complete versus omitted intent is selected structurally from the field
list and real schema. Omission, supplied NULL and supplied empty values remain
distinct for every row. Native declarations own defaults, generation and final
constraints; current supplied-generated-value refusals remain explicit.

SELECT retrieval and assignment consume one cumulative query allowance. Source
callbacks use the same shared native allowance as capture and metadata; no mutable
native-budget borrow is held across those callbacks. The complete original read
reaches its required EOF and finishes sorting, UNION promotion and eager work
before assignment and the single consuming native batch finish. Self-append
never reads inserted rows. A failed read or assignment cannot produce an appended
prefix. An empty result still performs native admission and can return zero;
a successful batch reports its actual inserted count without a UI-imposed ceiling.

At native finish, the worker's clock authorizes source-qualified needed stored
Date/Now defaults. For SELECT append that finish follows complete
retrieval; defaults sample at most once for the batch, and empty requests,
complete supplied values and unneeded defaults do not sample it. SELECT's explicit
query providers retain their separate read-query context. The captured default
civil reading or exact absence remains in the original TCNA5 intent; confirmation,
saving and recovery do not resample it. Explicit clock calls in VALUES remain
outside its closed profile. Generated/default-clock composition and native Access
statement/row timing are not established by this review policy.

Review returns `QueryInsertReview` facts (table, document revision, inserted rows
and review identifier) plus a separate opaque `ReviewedQueryInsert`. There is no
matched-old-row count. The shared GUI effect is `Insert { inserted_rows }`, with
zero, one or multiple records. The original SQL/tab/document/publication and
confirmed inputs transfer into the review owner; the expected action kind must
match the effect. Review holds no exclusive native lease or journal.

`SaveWorker::start_query_insert` consumes this distinct capability through the
same nonreplaceable action-save owner. Its private INSERT plan retains the exact
`NativeJournalInsertPlan` family: Complete, AllocateEof, CompleteTyped, Omitted,
Retained or Clock. Fresh `stage_reviewed_insert_with_budgets` checks the complete reviewed
source, rederives native admission and deterministic defaults from original
requests and retained inputs, and requires complete rebuilt images and
inserted-count agreement before journal creation. SQL, parameters and host
providers are not replayed. The original TCNA intent is not converted into
expanded rows or another family. Fixed and growing candidates retain their
original journal geometry.

The action query/native/comparison/proof/persistence allowances remain separate
and cumulative. No/Escape before acceptance preserves previous query results and
changes no bytes. After acceptance, cancellation is request-only and the real
save/recovery owner and terminal outcomes survive until acknowledgment. Successful
acknowledgment freshly opens the source, restores the SQL draft/tab and clears
obsolete snapshots without rerunning INSERT or inferring generated record IDs.
Native saved-action persistence, append query-designer workflows, broader target
and expression contexts, required-program execution and remaining native profile
qualification stay unfinished. See the
[sealed INSERT contract](../access/writes/REVIEWED_INSERTS.md) and
[scratch action workflow](../ui/SQL_WORKSPACE.md#reviewed-local-action-queries).

Retained nongenerated tables with manual single-LONG indexes use the distinct
TCNA11 original through the existing Retained plan and V3 recovery owner. Actual
CREATE/save/reopen and indexed UPDATE/save/reopen sources can then accept normal
VALUES/SELECT insertion. Source/default/program/constraint checks remain native;
metadata selection never substitutes for consuming admission. Multiple indexed
fields and ordinary companions are supported within existing DATA/INDEX capacity.
The [indexed insertion checkpoint](../../tests/results/queries/manual-indexed-insert-workflows-2026-11-12.json)
checks SQL NULL/values, real row-add omission, compressed-index companions,
self/join/aggregate SELECT staging and late-error preservation through actual
save/acknowledgment/reopen. General key families, allocation and native Access
qualification remain separate.

## Reviewed offline row insertion

The same `offline-edit` worker now accepts BeginInsert/ReviewInsert. InsertTarget
contains a document revision and table name, with no invented existing row handle.
The metadata draft supplies original field names, input carrier descriptions,
reader nullability and `InsertField::auto_number`. The marker comes from the
actual inert native `ColumnFeatures` metadata, aligned against the insertion
schema by complete field count and exact names. It is not inferred from an ID
name, scalar type, last-issued counter or displayed value, and does not select
Increment versus Random/replication-ID generation semantics. Metadata inspection
does not promise that a complete row will pass native admission.

Ordinary fields retain explicit Omitted or Value intent, with NULL separate from
literal text; their UI text survives choice changes. AutoNumber-marked fields
remain omitted in this reviewed application-input contract. Hosts can show them
as read-only `(New)` rather than offer supplied/NULL input. Review independently
rejects both supplied values and explicit NULL for these fields, even if a caller
bypasses the renderer. The native planner still owns generator-mode, counter,
constraint and index admission. This application-input policy does not change or
ban the separate explicit SQL/engine append contracts, which retain their own
native qualification.

Within the existing qualified Increment source profile, ordinary omitted
companions first resolve a supported stored default. Only complete inspected
absence of a DefaultValue declaration allows NULL for an admitted nullable
carrier. Required=true then rejects that resolved NULL through the normal native
field check; AllowZeroLength does not turn omission into empty Text. Explicit
supplied NULL is never replaced by a default, and supplied values keep their exact
carriers. A present empty, malformed, unknown or executable default remains an
error rather than falling through to NULL. Boolean NULL remains unsupported, so
an omitted Boolean companion without a default still refuses.

This resolution happens in the engine, independently in producer binding and
proof over original metadata. Runtime and UI retain the original Omitted intent
and hidden raw text; they do not manufacture a supplied NULL or amend a default
property. The selected TCNA2/TCNA6 intent retains original presence and the complete
BEFORE binding for its existing source family.
Source admission, supported carrier families, ownership/index profiles, Required,
validation/data-macro eligibility, resource limits and fresh save reconstruction
remain unchanged. The existing present-Int32 restriction on indexed companions in the multiple-owner
route remains in force. The non-generated resolver's existing NULL-absence behavior is separate
and unchanged. See [normal Increment insertion](../access/writes/NORMAL_INCREMENTING_AUTONUMBER.md)
and Microsoft's [omitted-column contract](https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/insert-into-statement-microsoft-access-sql).

Qualified current sparse histories select TCNA7 from original metadata before
consuming source/default admission. This separate source preserves unused property
dictionary names and retired native/variable slots while validating new records
through its own current-INSERT purpose. Existing all-LONG sparse generation stays
on TCNA2/6; a refused source is never retried under a different family. Original
presence, generated counter, physical slot/index references and exact BEFORE/AFTER
reconstruction remain mandatory. `NativeJournalInserter::new` stays metadata-only;
new source qualification occurs during review, with no implicit clock sampling.
See [current sparse INSERT](../access/writes/NORMAL_ACE_INSERT.md#current-sparse-metadata-and-original-presence).

Review rechecks the actual native AutoNumber markers, requires their omission,
then parses ordinary supplied text against actual declared types and runs the
normal presence-bearing native INSERT planner over the captured image. It returns exact
reviewed inputs, a one-row count and an opaque consuming ReviewedInsert capability.
No native file lease is held while the user types or considers the review.
Formatting preferences never alter these inputs or substitute displayed values.

SaveWorker accepts either a cell update or insertion under one nonreplaceable
owner. Insertion apply captures the same exclusively retained descriptor used for
its exact original-image comparison, then reconstructs the normal plan with the
retained omissions/values. It uses the existing journal, receipt, cancellation,
recovery, release and acknowledgement lifecycle. Source drift refuses before a
journal is created; any retained session still requires explicit release.

The desktop's matching save owner routes outcomes back to the insertion dialog.
An acknowledged successful insertion reopens the actual source and refreshes the
same table from its first page. It does not invent an inserted native row identity
or promise that a later-page row is visible on that first page.

The current operation supplies one row, with fields selected from the admitted
native insertion schema. There is no separate host field-count or per-cell/total
UTF-8 quota. The normal planner decides actual format/schema/index and
required-program eligibility. Qualified constant defaults, NULL fallback and
Increment AutoNumber use ordinary admission. This service supplies no clock or
random provider, so defaults needing those capabilities remain refused. Encrypted
and packaged sources are read-only here. This adds no general create-table, multirow, external-source or inline
Access autosave guarantee. See [normal INSERT](../access/writes/NORMAL_ACE_INSERT.md).

New connected runtime scenarios save the initial schema into the actual canonical
blank, reopen it through its content witness, then use this existing insertion
review/save path for ID-only, ID-plus-Long-Integer and ID-plus-Short-Text tables.
They check original omission through review, native-generated first ID, stored
companion values, one-row rather than schema completion, journal cleanup and
ordinary reopening. A separate refusal case keeps the file unchanged when app
input supplies an ID or NULL. All six focused runtime insertion tests passed
locally on macOS on 7 November 2026, including these two new connected cases and
the three initial schema variants. This is not a full-runtime regression run,
Windows filesystem-journal observation or native Access comparison.

The initial-table route authors checked constant defaults and explicit field
policies through the property-lowering contract above. Existing policy-free
TCNT0001/TCNT0002 schemas and absent defaults remain distinct from TCNT0003
policy-bearing and TCNT0004 wider-default declarations. Omitted companions use the insertion service's
qualified stored policies and inspected absent-default NULL resolution described
above; the UI never supplies a guessed record value. New
Short Text authoring records an explicit AllowZeroLength=true UI default, with
No remaining a deliberate UI alternative. The lower-level native API also retains
absent declarations. Empty Text still requires the native insertion route's actual
explicit policy; an absent declaration does not bypass that coverage gate.
The unsaved schema retains a raw first-record buffer,
followed by explicit row review after schema saving. Inference from entered data
and implicit Access autosave remain separate work.


### INSERT input retention and guarded retry

`ReviewedInsert::retry_witness()` exposes an immutable `InsertRetryWitness`
issued during actual row review. It retains the exact original source bytes,
path and target through shared immutable ownership, without another full-image
copy. It grants no rollback, replay or save authority.

An explicit `Command::OpenInsertOriginal` captures the source under normal read
limits and compares every original byte, charging comparison work and checking
cancellation. Only a match publishes a fresh document revision. Drift returns
`InsertOriginalSourceChanged`; it never falls back to ordinary Open, begins an
insert or reuses an old review. This establishes content equality rather than
physical file identity or a continued namespace lease.

`InsertRetryEvidence` accumulates only the matching insertion operation chain.
It captures `stopped_before_target_writes()` from the original Apply and current
known outcomes from later recovery/release. A historical last-completed receipt
does not establish the current result. Release alone is not undo. Observing a
committed/replacement outcome prevents treating the same attempt as retryable.
Even no-write/original-image evidence requires resource acknowledgment, explicit
user retry, guarded opening, actual fresh field metadata and a new consuming
Review/Apply. Display diagnostics cannot establish eligibility.

The desktop retains exact input independently of native capabilities, including
text hidden under omission/NULL. Failed/uncertain saves offer read-only copying
or explicit input disposal; copying and disposal never mutate the database.
Eligible retry returns to editing only after the guarded read and fresh binding.
A recovered original image is not an inserted row, and source-drift refusal
keeps the complete input available.

## Reviewed offline row deletion

ReviewDelete captures a document revision, table and original row ordinal. The
worker binds that ordinal against its complete native snapshot, preserves the
qualified field captions/control/format facts for confirmation, and runs the
normal single-row DELETE planner. The returned display review cannot authorize a
save: only the separate opaque ReviewedDelete capability can enter SaveWorker.
No native lease is held while the confirmation is visible.

Apply uses the same save owner and durable journal as cell editing and insertion.
It compares the complete reviewed image against the fresh exclusively retained
capture, binds a fresh snapshot-local handle, and reconstructs the normal plan.
Original byte equality, required programs, native constraints, relationships,
indexes and preservation gates remain mandatory. Source drift refuses before
journal creation and retains any actual resource owner for explicit release.
Cancellation does not manufacture rollback or discard a completed receipt.

After successful acknowledgement the host reopens the actual source. The next
view ordinal comes from the complete reviewed membership: the next remaining
record, the previous last record, or zero when empty. It does not use a declared
row count or a browser page prefix, and it is not a native mutation handle.
Query output, system tables and absent records cannot issue the UI intent.
Native filtered/sorted views retain checked original ordinals instead of treating
a displayed position as a source ordinal.
The shared adapter also selects qualified retained-schema ACE16 sources after
DROP → ADD → rename and current INSERT. It binds resolved original row witnesses
to TCND0002 and preserves that family during review reconstruction and cold
recovery; ordinary TCND0001 sources keep their own admission. Deleting the final
live row preserves generated-counter history for a subsequent New row operation.
Current source geometry remains an implementation qualification boundary, not an
Access row or file-size limit.

The existing plain-source and offline save limits apply. This route
adds neither bulk deletion nor record-history Undo; a later undo would be a fresh
validated native operation. See [normal DELETE](../access/writes/NORMAL_ACE_DELETE.md).

## Native table filtering

Selection filtering reads the original scalar from the immutable native source,
using the exact revision/table/field/source ordinal supplied by the host. The UI
never reconstructs the predicate from displayed currency, date, checkbox, NULL
marker or rounded text. The initial operations are Equal and NotEqual for an
entire selected value; selected stored NULL becomes IsNull or IsNotNull. Empty
text remains a typed text value, distinct from NULL. Partial text selection,
Filter by Form and advanced expressions are not supplied by this service.
Calculated/complex/unqualified selected fields and Binary predicates refuse
explicitly.

`DescribeFieldFilter` inspects an exact revision/table/column without requiring
any user record, including for empty tables. Its returned `InputHint`, nullable
reader declaration, eligible operators and optional ANSI pattern mode are
informational. `ApplyFieldFilter` independently checks that source, declaration,
operator, operands and optional opaque base handle again; metadata is neither an
edit permission nor a retained operation capability. An explicit enabled/off
witness accompanies the exact base filter ID.

Entered numeric/date common filters support Equal/NotEqual, ordered comparisons,
inclusive Between/NotBetween, and IsNull/IsNotNull. Between accepts reversed
bounds, retaining the shared eager comparison service; it does not normalize
NULL into an ordinary value. Ordinary negated comparisons also exclude NULL.
Typed date operands use the existing invariant ISO entry syntax, rather than
reparsing regional display text. Boolean, Guid, Binary, calculated and complex
fields are outside this common-filter profile. Existing qualified Boolean
selection filtering remains separate.

Numeric bounds are query operands rather than values to be written into a
field. Fixed numeric fields accept exact Decimal operands, including fractional
and out-of-storage-range thresholds; Currency bounds are not rounded through
CCur and integer bounds are not narrowed to their storage widths. The shared
exact parser reuses the conversion grammar but refuses discarded nonzero digits
outside the 96-bit coefficient/scale-at-most-28 envelope. Existing CDec rounding
behavior is unchanged. Single/Double operands additionally require their parsed
carrier's shortest decimal spelling to represent the same exact decimal input:
`0.1` and `0.1000` are accepted, whereas Single `1.00000001` refuses precision
loss rather than silently becoming `1`. This canonical decimal round-trip guard
is an explicit engineering profile, not mathematical IEEE exactness or native
Access numeric type-promotion qualification. Localized numeric spelling and
unsupported precision refuse while retaining the previous view.

Entered Text Equal/NotEqual use native LIKE/NOT LIKE patterns, unlike literal
selected-value equality. Begins/Ends/Contains and their negations add the
mode-appropriate outer wildcards without escaping or rewriting the user's
pattern. The successfully inspected absence of the database query-mode setting
selects ANSI-89; known ANSI-92 selects its grammar; unknown mode refuses.
Qualified native weighted comparison providers are required, with no binary or
system-locale fallback. Pattern negation excludes stored NULL; present-empty
Text remains distinct. Reapplication resolves the fresh source's pattern mode
and field policy instead of retaining an old compiled matcher. Arbitrary SQL
filter expressions and dynamic date presets are not supplied.

Distinct retained fields are bounded by the observed native schema. Applying a criterion to
the same exact field replaces that field's previous criterion; different fields
combine with eager AND semantics. Every criterion evaluates for every traversed
source row, even after an earlier false/unknown result. Native field comparison
policies and the existing scalar SQL comparison service govern equality; stored
representation equality is not SQL equality. In particular, signed numeric zero
representations can compare equal. Unknown text policies are never replaced by
binary comparison; NULL predicates do not activate unused collation callbacks.

The membership scan uses one projected native cursor with cumulative work and
cancellation controls and completes checked EOF before returning anything. A
failure or later count mismatch cannot publish an earlier matching prefix. The
retained membership map contains ascending, unique original ordinals, rather
than copied table rows or filtered display indices. A separate checked display
permutation records the requested native sort. Filter pages separately carry visible offset,
original ordinals, matched/source counts and `has_more`; disabled filtering shows
the source membership while retaining the criterion-match count and definition.
No filtered position can acquire native identity through `offset + displayIndex`.

An opaque cloneable `FilterHandle` shares immutable typed criteria, exact type
constraints and membership through Arc. A private per-Document Arc witness binds
its row rights independently of the public revision counter; another worker with
the same revision number cannot reuse the handle. There is no hidden active
filter or registry that evicts old published handles. A candidate command takes
an explicitly matching base handle or explicitly starts a new definition. The
host keeps its old handle/page until a complete matching replacement is accepted;
canceled, failed and superseded candidates drop normally. Toggle off/on keeps the
issued definition; Clear All drops its predicates while retaining the sort. A
selection made while filtering is off starts fresh predicates but retains the
existing sort. The selection target explicitly witnesses that activation mode.

Each visible page reads one original contiguous band covering at most 100 mapped
rows, then presents only those selected indices. The existing normal browse
profile retains native Caption, Format, display controls, stored-calculation
provenance and complete stored collection summaries. Unselected band rows are not
converted into UI cells. The native band allocation is still fully charged;
sparse large bands can exhaust the ordinary allowance rather than silently omit
fields or reset the budget for each selected row. Existing complete collection
snapshot limits remain unchanged. An empty filtered page publishes qualified
metadata headings without fetching an unrelated source row.

Map construction charges actual criterion/name copies, schema-name comparisons,
map capacity and handle storage. It no longer has a fixed implicit byte/work
quota. Entered operands retain exact operator arity without a separate 64 KiB
UTF-8 input cutoff. Native,
comparison, pattern and presentation phases retain distinct cumulative counters
and cancellation. No counter refills per source row, field or page. Explicit
caller quotas can refuse work; failure never substitutes an incomplete row map.

Saving/reopening changes the document witness, so old filter handles must refuse.
`FilterHandle.definition()` instead returns opaque cloneable preferences with
only table, typed predicates, sort and declared type constraints; it carries no row map
or old source rights. Explicit ReapplyFilter validates the new revision and exact
field declarations, resolves fresh native comparisons, scans again through EOF
and returns a new handle/map/page. It preserves enabled/off state and clamps the
requested visible offset to existing membership (zero when empty). The desktop
uses this only after a matching acknowledged save and fresh Open; it never
reuses old filtered ordinals as new-source identities.

Microsoft's [filtering workflow](https://support.microsoft.com/en-us/access/apply-a-filter-to-view-select-records-in-an-access-database)
and [record-editing guidance](https://support.microsoft.com/en-us/access/ways-to-add-edit-and-delete-records)
provide the selection, replacement, toggle and record-position target.
Microsoft's [Between contract](https://support.microsoft.com/en-us/access/between-and-operator)
and [Access/ANSI comparison](https://support.microsoft.com/en-us/access/comparison-of-microsoft-access-sql-and-ansi-sql)
specify inclusive bounds, NULL behavior and Access's reversed-bound distinction. Local
acceptance covers 205 source rows across filtered pages, same-field replacement,
different-field AND, typed NULL/empty and signed zero, eager nonfinite errors,
failed/canceled candidates preserving old handles, cross-worker witness rejection,
EOF failure and explicit fresh-source reapplication. These headless checks do not
establish native Access filtering or cross-platform GUI parity.

## Reviewed replacement of a Find occurrence

With offline editing enabled, `ReplaceFindMatch` accepts the exact successful
Find request and found record/field/UTF-16 span, literal replacement text and an
optional issued filter handle/mode. It checks the current document revision,
source witness, visible membership, scope, native field/control policy and exact
match boundaries against the immutable raw source. It revalidates that occurrence
in place; it does not run Find Next again, advance to a different match or replay
an old search after reopening. Input masks, lookup/non-textbox controls and
unqualified fields refuse rather than bypassing normal native admission.

Current supported carriers are raw Text and unformatted Byte/Int16/Int32/Int64.
Text replacement splices precisely the checked occurrence into the full original
text without normalizing it. UTF-16 positions are mapped to valid UTF-8 character
boundaries; a span inside a surrogate pair refuses. Find patterns retain their
native mode/case policy; replacement wildcards are literal characters, without
capture expansion. Integer replacement operates on its exact canonical integer
spelling and passes the existing invariant typed parser. Formatted numeric/date
replacement requires a qualified regional conversion contract and currently
refuses; displayed currency/date text is never reparsed as invariant input.

An empty replacement deletes only the matched substring. The resulting edit
input is explicitly non-NULL Text, including a present-empty value when the
entire text is removed. Stored NULL matches refuse and require an explicit typed
edit; native automatic Whole Field blank-to-NULL versus empty behavior remains
unqualified. Existing review controls expose the NULL distinction rather than
silently equating NULL, empty Text and the literal word `NULL`.

Replacement returns an ordinary `EditDraft` containing the runtime-computed full
value. It neither reviews nor saves automatically. Explicit Review uses the
existing native planner, field constraints, exact original image and consuming
`ReviewedEdit`; Apply uses the same retained SaveWorker outcomes/recovery and
fresh leased source checks. This reviewed workflow is a deliberate current
interaction difference from Access's immediate Replace button. Refused candidates
leave the earlier valid edit draft intact.

Match preparation and ordinary BeginEdit are separate snapshot passes, with no
offline lease held while the user considers the result. Native, comparison,
match and presentation counters remain independent without implicit product-size
quotas. Literal replacement/final edit input has no additional host byte quota;
native Review and Apply retain their actual qualification and reconstruction
contracts. Counters do not reset per row or substring.
Replace All is not supplied by this single-occurrence operation:
a complete batch requires its own one-image native admission and consuming
batch save capability, rather than a loop of independent cell commits.

Microsoft's [Find/Replace contract](https://support.microsoft.com/en-us/access/use-the-find-and-replace-dialog-box-to-change-data)
documents partial-field search, literal replacement characters, blank replacement
and lookup restrictions. Current wildcard match-span selection and native
case-sensitive parity retain the Find qualification limits; successful headless
review is not a Windows Access replacement comparison.

## Visual query-design services

`tablecraft-builders::query` owns the working headless visual draft, native QBE
criteria composition, typed owned-AST construction and conservative SQL import.
It depends on the owned SQL/schema contracts, without GUI, runtime, engine or
file dependencies. Runtime commands only qualify current-document metadata and
compose this service. Shared UI imports that actual model rather than defining
a second draft or interpolating source identifiers into SQL.

`DescribeQueryDesign` accepts a table-name selector or an existing
`SavedQueryTarget` containing the document revision, actual object ID and exact
name. Its response echoes the verified selector and returns either complete
ordered `DesignTableMetadata` or typed `Unsupported`, `Parameters` or
`NeedsSchemaDiscovery` availability. Catalog identity is verified even when
retrieval reconstruction is unsupported. Cancellation, allocation, source,
corruption and resource failures remain errors, not cached unavailable results.

Physical table descriptions retain native scalar-reader facts and unknown or
complex declarations. Named descriptions reuse the Access source's completed
inert `SavedRead` and the query owner's metadata-only `describe_named_query`
contract. Static SELECT, UNION and fixed-heading crosstab outputs retain their
names/order; NULL, dynamic and structured output types retain unknown scalar
metadata.
Duplicate names that cannot identify QBE fields refuse without renaming them.
Direct/transitive parameters and execution-phase schema discovery do not run
while adding a source. This reads no user records, opens no stored linked target
or provider, and never invents headings.

`BuildQueryDesign` and `ImportQueryDesign` check the document revision and resolve
logical table/query names through the same metadata owner. One NativeSource and
cumulative native allowance cover the whole operation and its dependencies;
fresh descriptors accompany the owned draft/canonical SQL. Build/import neither
execute SQL nor modify saved queries or the database. A successful design is
syntax and static source metadata, not a native table-write, action or definition
Save capability. Query graph occurrence IDs never substitute for native source
identity. Explicit execution and native Save retain their independent services
and qualification.

`BuildQueryDesign` owns an immutable `Arc<QueryDesignDraft>` shared with the
submitted UI witness. The worker borrows that payload while building; it does
not copy the submitted draft at dispatch. The mutable editor stays independent,
full content/revision checks remain, and UI retention charges complete logical
payload plus shared-control/out-of-line storage. This changes ownership, not
native admission or query execution rights.

The initial editor permits eight source instances with optional explicit aliases,
seven explicit field-equality join edges, 32 grid columns and eight alternative
criteria rows. Fields selected from metadata become typed source-ID/column
references; native identifiers never become SQL prefix/suffix fragments. The
owned formatter supplies canonical quoting. Projection, optional alias, Show and
left-to-right sort choices remain distinct. Hidden columns can still filter or
sort. Grid cells on the same criteria row combine with AND; nonempty rows combine
with OR, while blank rows add no unconditional branch. Contextual field criteria
support comparison shorthand, compound comparisons, Between, In, Like, Is Null
and quoted or simple bare Text values. Computed and aggregate criteria use
explicit expressions or qualified leading-operator/keyword shorthand over the
captured operand AST; bare wildcard patterns require explicit Like. Join
orientation and Inner/Left/Right kinds are explicit, never guessed
from names. Cyclic and compound-edge join graphs remain outside this initial
profile.

The Field row renders and edits an explicit `Alias: operand` through the shared
builders/SQL owner. The alias is output-name data; the operand retains its typed
source instance independently of focus, including repeated aliases of the same
native table and fields with spaces or quoted punctuation. Committing an arbitrary
expression revokes that field anchor rather than inferring a source when the text
later resembles a local name. Normal Build still checks the actual metadata and
query semantics; the editor does not implement another SQL grammar.

Incomplete Field text remains owned data through blur, another-column edits,
parking and fresh-source preference restoration. It blocks Build/Run and stale
queued replies cannot replace it. Escape in the focused cell or its explicit
Cancel command restores that cell's captured baseline. Until it is finished or
cancelled, tab close and destructive document Open/Create/Exit requests retain and
reveal the affected draft. This temporary editor boundary does not add native
saved-query creation or Save As support.

An acknowledged native save follows its existing receipt-owned synchronization
path rather than a destructive user Open. A fresh guarded reopen preserves raw
Field text and tab identity as preferences, drops old query results/native handles
and clears source hints. A saved receipt or restored draft does not revive an old
document revision or execution capability.

The draft retains an explicit Totals mode, a role for each column and complete
owned SQL parameter declarations. The ten roles are Group By, Sum, Avg, Min,
Max, Count, First, Last, Expression and Where. Group By retains grouping keys,
including hidden keys; aggregate roles use captured operands. Where columns must
already be hidden and unsorted and contribute record filters before grouping.
Other criteria contribute HAVING conditions. Criteria alternatives stay within
their clause; unrepresentable cross-phase OR combinations refuse without changing
the draft. The current editor refuses turning Totals off while nondefault roles
or aggregate expressions remain; it does not reset those choices implicitly.
This is an editor qualification boundary, not native toggle-off parity.

SQL import accepts only a SELECT representable by this model, including qualified
grouping, aggregates, HAVING and declared parameters. It rejects UNION,
external/derived sources, subqueries, unsupported join conditions
and other omitted clauses. The draft retains the SQL-owned selection predicate, including positive TOP
counts/percentages and DISTINCT/DISTINCTROW combinations. A canonical round-trip
proof preserves that predicate, projection, aliases, join tree, clause ownership,
criteria grouping/order, sorting and typed declarations. Transparent relation parentheses and recognized aggregate call-name
case are normalized; field and alias spelling remain owned. Unsupported
criteria decompositions and changes to evaluation order refuse, leaving the
caller's existing SQL and draft intact. Actual source fields take precedence over
unqualified declared parameters; a qualified missing field cannot become a
parameter.

Design Run uses the same issued inspection, discovery, typed parameter prompt
and explicit execution services as SQL View, retaining the options captured by
the originating Build. Cancel preserves the owned design, declarations and prior
results. Shared publication binds the actual tab, document, draft revision and
SQL; matching complete results retain Design provenance. Matching Design Run
cancellation revokes its actual worker request; stale or ordinary SQL identities
do not become Design cancellation authority. Build/import never execute a query,
and a successful design still does not establish native or expression eligibility.

Combined editable text is limited to 64 KiB. The public parser additionally
retains its byte/token/depth ceilings; generated SQL must pass those same bounds.
Metadata has separate eight-table/1,024-fields-per-table/1 MiB name envelopes and
rejects duplicate or invalid names. Hosts use the owning text-accounting and
metadata validators for admission. Runtime retains ordinary native/presentation
pools and checks cancellation before/after bounded pure construction. No mutable
runtime design registry, native lock while editing or implicit preview execution
is introduced.

## Native datasheet totals

`DescribeTotals` returns native headings and their eligible aggregate operations
without reading user records. This metadata is informational. `Totals` accepts an
exact document revision, table, optional issued view ID, enabled/off mode and
opaque base handle. Another worker's handle refuses even if its public revision
counter matches. Requested distinct fields must belong to the observed native
schema; omission means no
aggregate, rather than an invented count or default operation.

The service reads one projected native cursor through checked EOF, using the
active filter membership or the complete source when filtering is off. It checks
source cardinality and every retained selected ordinal before publication,
including for a request with no aggregate fields. Sorting does not turn the
operation into visible-page arithmetic. A failed, canceled or superseded request
publishes no partial total and leaves prior view handles valid.

One typed SELECT aggregate model is composed directly, without SQL interpolation,
and evaluated through the existing query-owned kernels. Count ignores NULL but
counts present-empty Text; there is no Count(*) or distinct-count substitution.
Numbers support Count, Sum, Average, Minimum, Maximum, sample Standard Deviation
and Variance. Legacy Date/Time supports Count, Average, Minimum and Maximum.
Date/Time Extended currently supports Count, Minimum and Maximum; its mean is
not qualified by the existing kernel. Ordinary Text/Boolean/Binary/Guid fields
are Count-only. Complex, calculated and unqualified physical layouts have no
advertised operations. Empty or all-NULL inputs yield zero for Count and NULL
for the other aggregates; sample statistics with fewer than two values yield
NULL. These are current implemented boundaries, not a complete ACE 16 claim.

Derived cells have no native row or edit identity. Native date/Currency Format
lineage remains explicit. Legacy date means deliberately project the query's
Automation-serial mean into a validated derived date display. Currency means
retain the query's Double result in a separate `CurrencyAverage` display fact;
ICU formats its shortest decimal spelling directly to the selected currency's
minor units. There is no intermediate CCur/four-place write conversion or double
rounding. Raw retains that Double's shortest spelling. Stored Currency and its
Sum/Minimum/Maximum retain the original exact scaled-integer representation.

Each operation keeps the existing native allowance (512 MiB, 100,000 rows and
five million steps) separate from retained projected input (16 MiB/one million
steps), query execution (16 MiB, 10,000 rows and one million steps), native
comparisons (16 MiB/one million steps) and normal presentation output
(8 MiB/100,000 steps). The projection is retained once for all requested fields,
not separately for each column. Copies, names, vector growth and traversal are
charged; none of these pools resets per batch or field. Native admission of
100,000 rows does not override the smaller query-row ceiling: larger complete
inputs explicitly refuse rather than returning a prefix total.

Microsoft's [datasheet Totals-row contract](https://support.microsoft.com/en-us/access/display-column-totals-in-a-datasheet-using-a-totals-row)
provides the operation/type target. Headless acceptance does not establish native
Access formatting, numeric promotion or platform interaction parity.

## Native table sorting

Following Microsoft's [native sorting workflow](https://support.microsoft.com/en-us/access/sort-records-on-text-numeric-or-date-values),
SortView replaces the selected single native sort key or removes it with an
explicit absent SortSpec. It works with a plain table, a filtered view or retained
off-state criteria. It never constructs an SQL query or replaces native identity
with a read-only query result. ClearFilter removes criteria while retaining sort;
removing sort preserves criteria. Zero-predicate views are canonically unfiltered.
Multiple sort keys, custom list ordering and sorting complex/OLE/Binary/GUID fields
are not implemented by this initial native view service.

A complete projected cursor binds the selected field's exact declaration, counts
all source records and reaches checked EOF before publishing an order. Only
records admitted by the active filter have their sort keys validated, copied and
compared. Excluded nonfinite values therefore cannot fail an active filtered sort;
explicitly toggling the filter off can fail when those values enter the order.
Such failure retains the prior published handle and page. Strict relational keys
provide NULL-first ascending order, exact numeric widening and native weighted
text comparison without parsing displayed text. Descending reverses comparison;
equal keys keep their original source order. Text containing numeric characters
remains Text. Native text parity still requires the recorded Windows qualification.

Each immutable handle caches the requested mode's display permutation and checked
source-ordinal ranks. Its ascending predicate membership remains separate for
complete native traversal. Requesting the opposite mode computes a fresh bounded
order and page before returning a replacement handle with the same semantic
revision/table/view identifier; the previous handle is never mutated. A rank
request for an uncached mode refuses instead of guessing physical order. Native
Find uses the current display rank while retaining physical source ordinals.
After a successful save, explicit definition reapplication rebinds the selected
key and predicates against the newly opened source and issues fresh row rights.

Sorting has separate cumulative key-work, native cursor and membership/presentation
counters, without implicit product-size quotas. Retained permutations/ranks are
charged to the view's actual allocation accounting;
text comparisons use the existing independent native comparison pool. Full cursor
work, admitted key copies, fallible stable merge comparisons and rank construction
remain cancellable. A mode change uses a fresh explicit sorting phase, never a
per-record budget reset. Local checks cover complete 105-record descending paging,
stable equal keys, filtering/sort/clear interactions, exclusion of hidden NaN,
failed off-toggle preservation, fresh-source reapplication and native stored
format/control/calculation provenance. They do not establish native Access GUI or
cross-platform parity.

## Native table Find

`FindNext` captures the exact document revision, local table, field/table scope,
pattern, match mode, direction, previous source position and regional display
options. It searches the immutable native session through one `NativeBrowser`
projected cursor, including records beyond the currently loaded 100-row page.
It does not construct SQL, filter rows or interpret a query result's position as
an original native record. All scoped declarations, format/control capabilities
and comparison descriptors qualify before user-record traversal. Failure never
silently drops an unsupported field.

The scan reads complete batches through checked EOF before publishing either a
match or a negative result. A declared-count mismatch, later malformed record,
cancellation, missing source anchor or exhausted allowance returns an error,
including when an earlier prefix contained a match. Only candidate positions are
retained; the service does not materialize a complete table. Up chooses a prior
occurrence, Down stops at the end, and All searches forward then wraps. Continued
searches consume further occurrences within the same cell. Positions contain the
original row ordinal and exact field name plus a consumed UTF-16 range; valid
surrogate pairs are not bisected, including zero-width continuation.

FindFiltered additionally requires the exact issued native view and an already
computed display mode. It checks that admission before scanning, including an
empty membership or absent pattern. Filtered searches exclude nonmembers while
still completing the physical cursor; sorted searches choose occurrences by
checked display rank, original field order and UTF-16 span, preserving the
original source ordinal for the matching page and later guarded editing.

Pattern compilation happens once per command. Any/Whole/Start matching uses the
shared bounded wildcard frontier and stored ANSI-89/ANSI-92 query setting.
Successfully inspected absence selects the documented ANSI-89 default; an unknown
setting refuses. Match-case off uses the exact qualified native field/default
weight provider. Match-case on uses a separately admitted provisional exact
UTF-16 literal/class policy for supported General/French descriptors. It does not
reuse insensitive LIKE or claim Windows linguistic case-sensitive parity. The
selected-start rule prefers the shortest nonempty consumed span, falling back to
an empty span only when necessary. Wildcard selection greediness and native
substring highlighting remain unqualified; the desktop currently selects the
matching cell rather than claiming Access-identical substring highlighting.

Formatted date/currency searches use the same renderer-neutral
`tablecraft-display::Engine`, captured `Options` and qualified native facts as the
UI. Native masks, lookup controls and unsupported custom formats refuse; they
never become approximate raw searches. Unformatted date searches require a real
regional typed-input policy and currently refuse. Unformatted Single, Double,
Decimal and Currency likewise refuse instead of guessing locale-dependent decimal
syntax. A table-wide unformatted search therefore refuses if its scope includes
such declarations, even when another field might match. Integer/text searches
retain the current explicit carrier presentation. Documented Find exclusions for
Yes/No and OLE Object are explicit; other unsupported fields refuse. Whole-field,
unformatted `Null`/`Is Null` criteria search typed NULL, and `""` searches actual
zero-length text; neither searches the UI's synthetic NULL badge.

Complex fields are outside this scalar Find profile. Their internal foreign keys
are never treated as searchable displayed values. A current collection cell does
not enable Find; table-wide search refuses a complex scoped field, while ordinary
field-specific searches retain their existing qualification.

Find has no additional 64 KiB UTF-8 pattern quota. Metadata, cursor, comparison,
pattern/span and presentation counters have no implicit product-size quotas.
GUI textbox presentation policy is separate from this shared runtime service. Explicit
resource failure is an error, not a completed negative search. Counters do not
reset per field or batch. Retrieving a matching page is a second explicit command,
and publication requires the same source revision, ordinal and original field.

Microsoft's [Find dialog contract](https://support.microsoft.com/en-us/access/use-the-find-and-replace-dialog-box-to-change-data),
[FindRecord behavior](https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/findrecord-macro-action)
and [wildcard reference](https://support.microsoft.com/en-us/access/access-wildcard-character-reference)
provide the behavioral target. Local tests establish full-cursor traversal,
repeated occurrences, wrap/reverse navigation, typed NULL, captured EUR display,
mandatory EOF validation and failure boundaries. These are headless implementation
checks, not native Access or cross-platform GUI qualification.

## Scratch query parameter service

`InspectQuery` accepts a worker-local document revision and bounded SQL text.
It parses syntax and resolves declared parameter specifications without opening a
native query source, binding tables, scanning records or consulting the clock or
random state. Inspection does not establish that the query can execute.

The returned immutable `InspectedQuery` owns the exact SQL and retains private
source identity as well as its document revision. It has no public constructor,
mutation API or automatic Debug/Serde output. `RunQuery` accepts that issued
target plus explicit literal inputs, rechecks both identity and revision before
input conversion, then uses the ordinary shared query executor and context.
A same-numbered revision from another worker is insufficient. Reopening a
source invalidates its earlier target.

Inspection also retains `QueryOperation::{Read, Update, Delete, Insert, Unsupported}`
from the actual parsed statement. SELECT/UNION and crosstab syntax classify as
Read; UPDATE, DELETE and INSERT have distinct classes. Classification still does
not admit unsupported action body shapes; other action/definition kinds
remain Unsupported. Classification
is inert metadata, not binding success or write permission. A string literal
containing UPDATE stays a read query. Hosts must dispatch by this fact rather
than parsing SQL themselves or retrying failed reads as writes. The connected
classification test uses unreadable table DATA and a counting clock to verify
that inspection scans no records, consults no clock and changes no bytes.

Scratch and saved queries share the actual declaration/input owner at
`query::parameters`: type constraints come from `tablecraft-query`, with at most
256 parameters under the existing parameter profile, without an aggregate UTF-8
byte quota. VALUE requires a chosen
concrete kind; SQL-looking text stays literal, and NULL remains a separate flag.
Input validation finishes before native source construction or context use.
The desktop's explicit scratch Run now uses this service to acquire declared
parameters through shared UI staging, then execute the exact retained target.
Parameterless SQL continues from the same explicit Run after inert inspection.
Desktop owns DTO/request routing and the runtime target's lifetime; query parsing,
parameter conversion and execution remain in runtime/query services. The
classified UPDATE, DELETE and qualified VALUES/SELECT INSERT routes use the same confirmed
parameter acquisition before reviewed action confirmation; only the sealed native
plan survives into save. Other action
kinds and persisted query definitions remain unsupported. See the
[scratch workspace contract](../ui/SQL_WORKSPACE.md#declared-scratch-parameters).

## Native saved queries and declared parameters

Open now publishes table and saved-query declarations from one inert
`NativeBrowser::inventory` capture. The native adapter retains all catalog kinds
and original identities; the current UI presents Tables and Queries. Opening
reconstructs no query body and executes no query or user code. Both catalog-to-DTO
passes charge/check every entry, including kinds omitted from these two lists.

`InspectSavedQuery` supplies a worker-local document revision, full scoped object
ID and original name. It reconstructs the supported owned read syntax through
`NativeSource::read_saved_query` and returns declared parameter specifications.
Revision is checked before native loading, then both ID and exact name are
checked against the reconstructed definition. Inspection does not bind sources,
scan user records or establish execution readiness. Unsupported action,
pass-through or malformed definitions remain visible catalog declarations and
return explicit errors when inspected.

`RunSavedQuery` is a separate request with literal named inputs. The query-owned
`resolve_parameter_type` supplies carrier and length/precision constraints, so
prompts do not duplicate SQL type lowering. Declared scalar kinds stay fixed;
VALUE requires an explicit concrete kind. NULL is an independent flag. Missing,
duplicate, unknown or mismatched inputs fail; unknown column errors do not invent
parameter prompts. Text is literal data, with no SQL interpolation or VBA call.
The same shared scalar conversion service supports editing and these inputs;
editing retains its exact unchanged DATE/float-carrier rule separately.

Input admission retains the existing 256-parameter profile guard; it adds no
aggregate UTF-8 quota for names, kinds or text, including text retained beside
NULL. Actual allocation/work accounting and cancellation apply independently of
query execution and final display publication. GUI textbox policy and retention
accounting do not become native parameter-value limits. A single native source and cumulative native allowance cover saved
reconstruction and subsequent execution/schema discovery. Query and display
limits remain the existing controls below.

Execution uses the existing SELECT/UNION/crosstab profile and schema-discovery
service and the [shared query context](#read-query-execution-context). No external
source registry, stored connection or VBA authority is added. Required unsupported
policies remain explicit errors. Text comparison uses the stored policies below;
the host does not guess unsupported policies, a locale or LIKE mode. General Access query
updateability remains separate work.

Saved results are complete buffered query results with no native source revision,
zero offset and no progressive suffix. The shared UI rejects a native/partial or
wrong-offset response instead of removing its provenance. Success/error replies
must still match the selected query, request and exact submitted inputs. Dirty
inputs clear their old result; a failed rerun with unchanged inputs retains and
labels the previous successful output. Saved and ad-hoc SQL text/results retain
separate selection slots. None of these results grants native edit, record or
collection-target capability.

## Native query text policies

Both ad-hoc SQL and explicit saved-query runs configure the Access adapter's
deferred database-default resolver before schema discovery. Available Text fields
retain their exact native policy identities; literal/default expressions use the
actual stored database descriptor. The existing General legacy/2010 and
comparison-only French legacy providers remain provisional native-weight models,
not Windows Access SQL qualification.

An unsupported default does not block numeric execution or plain projection.
Supported field policies remain usable independently. An operation that requires
an unsupported field/default policy fails explicitly, with no ordinal, system
locale or another-family fallback. Corrupt metadata, cancellation and resource
errors still fail during configuration. The same source/native allowance covers
saved reconstruction and execution; inspection alone configures no text policy.

One separate cumulative comparison pool allows 16 MiB and 1,000,000 steps per
query, shared by all resolved families and nested execution. It is independent
of native I/O, query execution and display quotas. The host supplies no omitted
VBA module Option Compare setting; explicit binary and supported database string
comparison modes retain their own contracts.

LIKE grammar remains a separate setting. Explicit query runs read the native
database property map through its checked Databases/MSysDb catalog roles, under
the same cumulative native allowance. Qualified `ANSI Query Mode` LONG/DDL values
0 and 1 select ANSI-89 and ANSI-92 respectively. The actual example supplies 0;
the 1 mapping has reference-supported synthetic checks, not a native Access
execution comparison. Missing or unsupported observations leave LIKE unavailable
without blocking numeric execution. Malformed metadata, role, cancellation and
resource failures propagate rather than becoming a guessed default.

Microsoft documents the
[per-database ANSI-89/ANSI-92 choice](https://support.microsoft.com/en-us/access/access-wildcard-character-reference).
This does not implement every SQL-mode difference. Database sort order,
application version and operating-system locale do not establish the option.
See [database properties](../access/schema/NATIVE_PROPERTIES.md) and
[native comparison admission](../access/queries/NATIVE_QUERIES.md).

## Limits and verification

Native, query, comparison and presentation work no longer receive fixed implicit
byte/row/step quotas. Explicit caller controls remain cumulative and independent.
Visible pages request 100 records; complete parent/child retention uses actual
source rows under the snapshot representation and any selected quota. A fetch
batch is not a database-size limit. Default page publication has no separate
8 MiB product ceiling.

Partial pages/counts are not published after failure. Generation checks remain
necessary even when cancellation is requested. Some host-entry and supported
operation restrictions still require individual review; removing invented data
quotas does not establish complete Access functionality.

Feature-local runtime tests use the public Worker and existing testkit inputs.
They cover immutable reads, failed opens/password retry, real queries, metadata,
stored caches, collection presence/counts, corrupt child refusal and mailbox
ordering/cancellation. Shared UI tests exercise copy, focus, provenance and
virtualization; these do not qualify native screen readers or Access behavior.
Native observations and current platform limits are recorded in the
[desktop guide](../ui/DESKTOP.md). Payload-free diagnostics remain governed by
[the tracing contract](../development/TRACING.md).

## Reviewed saved-field rename

`InspectFieldRenameSource` binds the document revision, true table/field names
and actual native column number. It observes the complete qualified source
without a proposed replacement, AFTER image or save lease. Direct native table
headers now carry their actual optional native number; SQL aliases and synthetic
headings do not acquire one from their displayed position or caption.

`ReviewFieldRename` issues exact presentation facts and a separate consuming
`ReviewedFieldRename` from the sealed native plan. The normal runtime now selects
the current or retained source language from original native metadata before
inspection and consuming review, independently of row count. Typed retained
profile7 admits qualified ordinary scalar declarations and property shapes;
canonical LONG/Short Text sources retain profile6. There is no retry from a failed
source proof. The retained routes handle deleted native ordinals and appended
live-property snapshots without moving prior OFF/history rows. The original empty
same-width profile1, empty fitted profile2 and dense populated Number replay
profile3 remain unchanged for explicit native callers and old intent recovery;
they are not fallback paths from a refused current source. See
[the native contract](../access/writes/FIELD_RENAME.md).

Profile4 qualifies the current unencoded ACE16/subversion-zero eleven-page image:
the actual single-user-table role graph, explicit Name AutoCorrect OFF, ordinary
row/index/constraint and NoRequired evidence, target metadata and exclusive
property ownership must all agree. NameMap/expression dependencies, calculated
fields, nonempty validation rules and nonliteral defaults refuse. Existing
record deletions, counter history and inactive name/row bytes do not themselves
require a creator-history replay or disqualify the source. Actual parser-bound
definition/property capacity still limits each proposal, and every byte outside
the proved metadata scope remains protected. This is not general imported-file,
arbitrary field-type, allocation-growth or native-program support.

For typed retained renames, exact native declaration/storage, complete original
constraints and literal properties, dependency/program absence and the fitted
one-page TDEF name frame must also qualify. Required/default values and all data
bytes remain protected. An ordinary nongenerated, unindexed field at ordinal
zero can qualify under profile7; joined definitions, indexed targets, unsupported
properties and non-ASCII namespace comparison remain outside that action. The
runtime uses the existing consuming review, V3 save/recovery and guarded reopen
services; it adds no separate UI mutation path.

Inspection returns the explicit shared fitted-ASCII policy only after this source
proof; equal-width, case-only, unchanged and differently sized proposals share
that same current family. Fitted shape is not a physical capacity guarantee.
Only clean unsupported-source failures become unavailable. Corruption,
cancellation, resource, conflict and preservation failures retain their typed
errors. No displayed boolean or review DTO constructs save authority.
`SaveWorker::start_field_rename` uses the
same retained offline worker and separate native/proof/persistence pools as the
other schema operations. Failed saves retain their actual resource owners.

Only ColumnRenamed-only receipts qualify the corresponding outcome facts;
row, query or options effects refuse. `OpenFieldRenamed` requires the accepted
capability's complete expected-image witness before a fresh document can publish.
Acknowledged persistence alone does not prove that the reopened file still
matches. An unchanged request still performs native review, then consumes to a
read-only witness through `into_unchanged_reopen`; it receives no save ID or
journal and must not be reported as a changed save. This also applies to
qualified populated sources. The desktop retains that read-only owner and blocks
conflicting edits until its exact witness reopens; the broader host editing guard
does not imply a running native save actor.

The [coordinated service record](../../tests/results/schema/field-schema-services-2026-11-09.json)
includes actual runtime save/witness, unchanged, stale and retained-failure cases.
The [shared field-name UI](../ui/FIELD_RENAME.md) now connects Datasheet/Design
proposals, exact close decisions and distinct checked replacement publication.
Normal-host interaction checks now pass, including real Design save/reopen,
unchanged review, close, duplicate rejection and retained sort retry. The
[coordinated record](../../tests/results/schema/field-workbench-workflows-2026-11-09.json)
retains failures and final evidence separately. The separate
source-free status-panel matrix has 22 successful renders and direct review of every image without clipping; compact
German/Japanese layouts retain the complete Ribbon through horizontal overflow. No-op review consumes
only its readonly
witness, and its presentation never claims a changed save. Scratch SQL remains
byte-exact; native filter/sort intent is freshly revalidated without rewriting.
No Microsoft Access or Windows rename-save comparison is claimed.

Current-profile acceptance now passes repeated grow/shrink/regrow and
row-edit/insert/delete-then-rename cases with independent complete images.
Normal desktop widgets and fresh MCP sessions retain nullable rows, tombstones,
generated history and checked reopening. These are separate executed checks,
not inferred from earlier profile3 or single-rename results. See the current
[verification accounting](../IMPLEMENTATION.md#repeated-field-renames-and-current-metadata--9-november-2026).

## Reviewed existing-table field additions

`InspectFieldAdditionAvailability` returns the original Number/Short Text facts
and `typed_declarations`, an immutable shared collection of validated
`TypedFieldAdditionAvailability` entries from the builder owner. Each entry binds
a typed default declaration to its measured maximum native name width for the
exact document revision and table. Each of the twelve default configurations is
inspected independently under the same cumulative allowance, without inventing
a name or constructing a speculative named write candidate. Missing entries are
unavailable; Number is not a proxy for Currency, Boolean or another subtype.
Malformed, cancelled and resource-limited inspection stays an error. Older
Jet/ACE sources acquire no admission from the retained ACE16 source proof.

`ReviewAddField` captures the complete source-free
`tablecraft_builders::table::FieldAdditionDeclaration`. Its old `NumberLongZero`
and explicit `ShortText` variants retain their original routes. The new `Typed`
variant carries a validated scalar declaration, Decimal precision/scale or native
Short Text UTF-16 width and compression. Number sizes use the shared builder enum;
no desktop type mapping or phantom TableDraft supplies native semantics.

TCAC12 captures one actual creation column using the shared type-default owner.
Required is false; Text also permits zero length. Numeric defaults are exact zero
in their selected carrier, Boolean defaults False, and GUID/legacy DateTime/Text
have no default. ADD preserves every existing record: an historically absent
Boolean reads False and other absent fields read NULL. Fresh omitted insertion
resolves the actual stored default separately. Required/default expression,
validation and broader property authoring remain unavailable in this gallery.

The shared pending-field editor reuses initial Design Field Size, Decimal
precision/scale and property controls. Raw invalid property text stays editable
and blocks review while preserving the last valid declaration. Every accepted
name/type/property edit changes the proposal revision, invalidating earlier
reviews. Actual source facts enable each family and Number subtype; altered
Decimal/Text parameters still require fresh complete native qualification.

The consuming `ReviewedFieldAddition` derives its `captured_origin()` from the
sealed native plan. `FieldAdditionReview.origin` is separate inert data. Gallery
consumers check both as `FieldAdditionOrigin::Gallery` against the exact submitted
declaration, including width and compression; SQL consumers retain the distinct
`SqlUnadorned` origin, including actual Text capacity and Decimal parameters, or
`SqlBinary` for explicit byte capacity. All use the nonreplaceable
`SaveWorker::start_field_addition`. Matching display facts cannot substitute for
the capability's captured request. MCP's gallery service explicitly refuses SQL
origins. Its separate `review_schema_sql` response owner accepts only actual SQL
origins and the matching native witness; both use the existing consuming worker.

Populated current-metadata ACE16 tables now use separate TCAC0008 Number and
TCAC0009 Short Text requests. Both retain the existing review, nonreplaceable Save
worker and guarded reopen. The captured native plan reports its actual declaration;
it never labels a Short Text request as Number. Short Text keeps old records
unchanged/NULL, with explicit width and compression and no default. Its separate
TCNI0015 operation updates present or absent historical Text fields using actual
stored field counts and checked expected values. It supports replacement, empty
Text, NULL and refill through the same typed cell-edit service as other supported
edits. The shared row capability also supports ID-only tables with an eligible
Text field. Desktop and MCP gain no independent native write path. Broader source
layouts, indexed targets and bulk historical Text updates remain unqualified.

Actual inert metadata selects one source purpose before native qualification.
Number retains TCAC0003/0004 for their supported creator prefixes and property
carriers; mixed fields or policies requiring the typed profile select TCAC0005.
Short Text selects TCAC0005. A failed qualifier or decoder never retries another
profile. The typed route reconstructs the canonical inert prefix and every
closed historical field-addition tuple before complete source comparison. Old
Number service requests and recovery languages remain separate supported
consumers; the unified gallery does not narrow their existing source admission.

On sources with the actual native database containment role, the separate normal
selector chooses the explicit-OFF purpose before any proof. The owned settled
source must qualify; no failed TCAC3–5 plan retries TCAC6. This fitted eleven-page
profile offers Number or TEXT(255)/compression enabled, and requires an ASCII
comparison namespace. Its readonly source inspection measures genuine encoder and
allocator capacity: the booleans mean some valid name can fit, while exact named
review remains authoritative. Low-level old Number services and TCAC1–5 requests
retain their original source languages. The same generic service consumes the
sealed TCAC6 plan, so there is no extra host-specific save endpoint or automatic
settings change. The [separate service record](../../tests/results/schema/field-schema-services-2026-11-09.json)
covers actual runtime and headless GUI saves, complete reopened images and the
historical later-event refusal; it does not inherit the historical passing count below.
The separate metadata-selected `AfterExplicitOffHistory` route now consumes a
sealed chronological replay plan and TCAC7 staged owner through these same
services. Runtime and actual GUI saves match four independently observed second
additions; a further raw-only case stays separate. Complete-image reconstruction,
per-kind measured capacity, one actor and the checked reopen witness remain
mandatory. See the [current coordinated record](../../tests/results/schema/field-workbench-workflows-2026-11-09.json).

The original creation-history composition and `StagedFieldAddition` owner reuse
fresh original-image requalification, the exclusive offline session and checked V2
journal. Retained TCAC10–12 plans use their separate checked V3 preparation and
recovery owners through the same runtime review/save interface. Cold recovery and settled confirmation reconstruct the exact declaration
under one cumulative allowance. Schema-only ColumnAdded receipts carry no row,
query or database-options counts. `field_addition_reopen_facts()` classifies only
that receipt scope; it grants no native authority. The same accepted capability's
complete `AddedColumnReopen` witness is required before fresh catalog publication.

The shared UI retains one naming/review/save/close controller for both kinds.
Save/Discard/Cancel binds the exact owner, draft revision and declaration; native
failure keeps the proposed name and deferred transition. Known saved AFTER plus
failed checked reopen retains its outcome and stale-source mutation guards.
Successful publication preserves tab identities/order, scratch SQL and preferences
while invalidating old native row/results handles; unrelated dirty drafts still
block the schema write. The bounded empty canonical ACE16 source, sixteen-field
ceiling, actual property-page ledger and single-rollover limits remain explicit
in the [native contract](../access/writes/ADD_COLUMN.md).

The [field workflow record](../../tests/results/schema/field-addition-gui-workflows-2026-11-08.json)
passes 1,505 unique selected checks, including all 248 runtime, 606 shared UI and
173 desktop cases. Five existing ignored cases are excluded. Actual mixed-field
saves and row inputs, declaration substitution refusal and N13/N14 budget/rollover
workflows pass. Strict lint and feature-configuration checks pass. Native Microsoft
Access interaction and actual Windows execution remain unqualified; earlier
Number records below retain their original scope.

## Reviewed existing-table Number additions

`ReviewAddNumberColumn` retains the same consuming `ReviewedNumberColumn` and
`SaveWorker::start_number_column` across the original first ADD and repeated ADD.
The engine observes the selected table's actual LvProp carrier through native
logical-root resolution; runtime calls one matching TCAC0003 or TCAC0004 planner,
without retry on refusal. Each planner rechecks its complete source and exact
Required(false)/typed-zero declaration. Read-only availability uses the same
selection and source proof, grants no capability and distinguishes known Source
refusals from failed/cancelled/resource-limited inspections. Older formats remain
unavailable before incompatible carrier inspection.

A private plan variant retains the sealed purpose through the nonreplaceable
worker and adapter. Both stages reuse schema-only ColumnAdded receipts, retained
failure/recovery ownership and the same complete-image AddedColumnReopen witness.
The host publishes no new revision from receipt alone. The previously qualified
Number Click-to-Add/name/Save flow repeats after successful checked reopening; their
saved facts, stale-source safeguards and other drafts retain the existing lifecycle.
The [native contract](../access/writes/ADD_COLUMN.md#repeated-number-addition-with-existing-external-properties)
defines the exact empty-table/property-history/page-capacity limits. TCAC0004
now permits one property-page rollover to immediate EOF page 11 and later fitted
page-11 bodies, within the existing sixteen-field ceiling; it retains the same
original declaration/framing and checked V2 lifecycle. A full page 11 still
refuses. Native proof, comparison and persistence use their existing independent
allowances, including during whole-history reconstruction.

The [rollover workflow record](../../tests/results/schema/number-column-rollover-workflows-2026-11-08.json)
includes a normal N13→N14 save, actual actor acknowledgement and full-image
reopen, followed by ordinary insertion with every Number field omitted. Fresh
reads verify generated ID1 and fourteen non-NULL zeros. The desktop exercises
those same native services through its ordinary widgets. No general column
alteration or older-format write admission follows from service reuse.

## Reviewed explicit database options

With `offline-edit` and `ace16-create`, the separate
`ReviewDisableNameAutoCorrect { document_revision }` request reviews only the
explicit source-bound disable-both operation. Its current creator source profile
and preserved bytes are defined by the [native options contract](../access/writes/DATABASE_OPTIONS.md).
The normal desktop now composes this service through its shared File Options
dialog. `SaveWorker::supports_database_options()` reports native save-platform
support independently of the current image's positive source eligibility. The
corrected composed functional workflow and scoped offscreen review pass.

`InspectDatabaseOptions { document_revision }` returns the same document revision,
`NameAutoCorrectState::{Missing, Absent, ExplicitOff, Other}` and a separate
`disable_available` fact. Stored-state inspection works on supported native read
hosts independently of save support. Positive eligibility reuses the complete
source preflight without allocating an AFTER candidate or retaining an exclusive
file lease. UI Unknown means unobserved, never OFF. Neither observation nor
eligibility grants native save authority; actual review requalifies the source.

A successful unlocked review returns `DatabaseOptionsReview` and a consuming
`ReviewedDatabaseOptions`; review never holds the native exclusive file owner,
creates a journal or changes defaults. `SaveWorker::start_disable_name_auto_correct`
uses the existing nonreplaceable worker and adapter resizable pair. It retains
owners and terminal failures across cancellation, returns unconsumed capabilities
for stale/busy start refusals, and rechecks the complete original before staging.
Committed or verified replacement receipts report only
`SaveDatabaseOptionsChange::NameAutoCorrectDisabled`; table/query changes and
matched/changed row counts remain absent. `database_options_reopen_facts` keeps
these scope checks in runtime rather than duplicating classification in the host.

The capability's `DatabaseOptionsReopen` witness is a read-only full-AFTER guard.
Ordinary successful Apply acknowledges internally before this read; retained
failure/cancellation and resource resolution retain explicit controls. After
actual save acknowledgement, `OpenDatabaseOptionsSaved` creates a fresh
read session only when every expected byte matches; a changed file refuses
without replaying the option action. A later table rename requires its own
explicit review/save. Unsupported save hosts retain explicit refusals.

Before review, the UI requires a separate exact close-objects confirmation bound
to the current revision, graph order/owners, active tab and confirmation identity.
Dirty stored-object drafts block this flow. On known replacement acknowledgement
plus successful full witness, a distinct options publication closes the confirmed
persisted tabs and invalidates native result/row handles. Source-free scratch SQL
text, IDs and preferences remain a TableCraft tool boundary, not a claim that
Access retains unsaved native Query objects. The neutral replacement graph owner
also serves field additions with their existing KeepAll policy; it supplies no
shared native write authority and never performs a generic Open/layout reset.

Failed/original outcomes retain the current graph. Failed full-witness reads keep
the accepted witness, saved outcome and cleanup state for retry. Explicit Return
preserves that history and blocks mutations against the stale source until a fresh
document open, while read/navigation/file/close transitions remain available.
Readonly cancellation retires the exact host state immediately because the worker
revokes reply publication; SaveWorker cancellation retains its terminal owner.
No implicit Name AutoCorrect change or Rename hook is introduced.

The same explicit service now also saves OFF after qualified empty creator
field histories using the distinct `TCDO0002`/profile 2. Source purpose is chosen
once from actual catalog-column LvProp map ownership, then exactly that source
proof and constructor run. The original `TCDO0001` source/decoder is unchanged;
no failed old qualification or decoder is retried as the new profile. The private
selected plan remains attached to the same consuming review, SaveWorker,
options-only outcome and full-image reopen witness.

Eligibility proves both source and actual fitted storage without allocating the
target AFTER or holding a lease. The current FieldHistory purpose requires an
11-page image, missing MSysDb, a sole latest user-property owner and one existing
page 10 with enough room for the OFF body and catalog append. N12's observed 596
free bytes qualify; N13's 71 refuse before review. The inert four-state observation
continues to work on ineligible catalogs; missing or unknown never means OFF.
No allowance was raised or reset. Equal-length V2 recovery accepts qualified
pending original/replacement mixtures; a foreign shortened or grown target refuses
without writes rather than inventing a tail.

The [field-history composition record](../../tests/results/schema/field-history-options-workflows-2026-11-09.json)
passes 991 unique selected checks with five existing ignored cases, including all
257 runtime and 179 desktop cases. It also retains the strict all-feature and
minimal ACE create+journal lint results. These checks exercise five independent
field-history sources and actual Number/mixed-history GUI saves, with complete
AFTER and scratch-text preservation. Prior UI suite/focused checks and renders
are not repeated or counted in that total. The later
[ADD-after-OFF service](../access/writes/ADD_COLUMN.md#number-and-short-text-after-explicit-off)
has its own source and verification record. Repeated settings changes and broader
storage/older native profiles remain work; the existing creator-OFF→table-rename
source stays separate.

The [coordinated Options record](../../tests/results/general/database-options-workflows-2026-11-08.json)
includes all 253 passing runtime cases and one existing ignored case. The broader
selected-package run and focused corrections also cover actual host cancellation
of acknowledged replacement reads, exact-witness Retry and failed-read Return.
These results are not a full-workspace or native Windows/Access qualification.
Nineteen offscreen frames pass layout assertions and direct visual review;
the final Return frames distinguish Hide details from closing Options.

## Guarded saved-query SQL edits

`InspectQuerySqlDraft` also presents qualified native saved UPDATE definitions
through the distinct inert inspection owner. Actual metadata chooses the body
family before reconstruction; document revision and scoped object ID/name must
match. The common paid SQL formatter renders declarations and ordered assignments.
UPDATE returns `Unavailable` edit eligibility and skips native write qualification;
inspection never samples the clock or acquires a row-action/save capability.
The ordinary `RunSavedQuery` retrieval command and SELECT-only restoration remain
retrieval-only. Explicit SQL View Run for an actual saved UPDATE uses
`InspectSavedQuerySqlAction` instead. It checks current document and saved native
identity, then compares the complete authored model and ordered semantic parameter
types with the stored definition before issuing inert parameter inspection.
The command and inspection share the same immutable SQL allocation. The returned
origin retains the actual saved selector and draft epoch; it grants no write
capability. Desktop verifies that origin against the current tab/request before
showing parameters. Confirmation then uses the existing consuming UPDATE review,
SaveWorker, ACK and full-image reopen, preserving the authored SQL and parked
editors without saving or replaying the QueryDef. Inert native body metadata is
independent of edit eligibility; SQL text and unavailable eligibility cannot
invent an action route.



The [saved-query editing contract](SAVED_QUERY_EDITING.md) defines complete SQL
review, consuming save/status ownership, semantic no-op witness reads and atomic
new-revision publication retaining other active/parked drafts. Query facts remain
separate from row/schema/settings outcomes. Only acknowledged known AFTER or an
explicitly unchanged review followed by the same successful full-image witness
can resolve exact visible text. Failed/original outcomes preserve dirty drafts;
Open/Create/close and unrelated writes cannot bypass them. The distinct `ReviewedQuerySql`/`start_query_sql` route now targets qualified
existing SELECT projection/WHERE fragments through TCQE0002; the low-level
literal TCQE0001 service remains unchanged. The [coordinated record](../../tests/results/queries/full-sql-expression-workflows-2026-11-08.json)
retains its selected passing checks and corrected failures. This route does not establish general
QueryDef creation/Save As,
Access 97–2019 write parity or native Microsoft Access save behavior.

## Reviewed saved-field deletion

`InspectFieldDropSource` binds the exact document revision, true table/field
names and actual native number. `FieldDropSourceInspection.source_eligible` is
an eligibility-only observation, with no candidate AFTER, lease, save support or
physical-fit promise. Populated source inspection validates actual rows/indexes
under the same explicit cumulative native budget. Only explicit unsupported source/target leaves become false; malformed,
cancelled and resource-limited reads retain typed errors. Unsupported builds
retain ordinary metadata and refuse unsupported editing explicitly.

`ReviewFieldDrop` creates `FieldDropReview` presentation facts and a separate
consuming `ReviewedFieldDrop` from the actual sealed native plan. Metadata selects
[the original empty-source or separate populated-tail ACE16 language](../access/writes/FIELD_DROP.md)
before complete source/target qualification. There is no error-driven fallback or
unchanged/no-op branch. Populated deletion retains all DATA bytes and row counts,
removes only the qualified native tail field and its live property group, and
uses a distinct TCFD0002 original request. Older TCFD0001 remains empty-source-only.
No write lease is held during confirmation.

The retained source also has separate TCFD3 and typed TCFD4 languages. The actual
original metadata selects canonical Number/Short Text or the supported typed
last-active declaration before qualification. TCFD4 retains complete original
constraint/property/program checks, exact native identity, at least one surviving
field, one-page definition capacity and the checked V3 save/recovery boundary.
Older languages remain closed; no source failure is retried as another family.
All DATA/INDEX bytes, retained counters and field/variable high water stay intact.
Successful schema publication does not authorize a subsequent row write: fresh
UPDATE and INSERT commands independently qualify the resulting source and bind
their own consuming reviews, including defaults and retired-record framing.

`SaveWorker::start_field_drop` consumes the capability through the real adapter
and the existing nonreplaceable retained worker, with separate native/proof/
persistence allowances. Failures retain actual resources and typed causes.

Only a ColumnDropped-only receipt qualifies `field_drop_reopen_facts`; ADD,
rename, rows, queries and options effects are distinct. The exact accepted
`FieldDroppedReopen` must match the complete expected image in `OpenFieldDropped`.
A terminal save and its ACK leave the original read session/revision/schema
intact; publication is allowed only after this full-image read succeeds.
Cancellation, changed source and failed reopen do not become deletion success.

The [checkpoint record](../../tests/results/schema/saved-field-drop-services-2026-11-09.json)
retains corrected native/recovery, actual adapter-file and runtime service cases,
plus source-free shared model/regression suites. The subsequent
[normal GUI workflow](../ui/FIELD_DROP.md) connects Datasheet Delete Field and
saved Design Delete Rows/Delete to these exact services. Metadata inspection
precedes local Yes confirmation; explicit Save repeats target admission through
the consuming review. Only full-witness publication changes the visible stored
schema. The [GUI record](../../tests/results/schema/saved-field-drop-gui-2026-11-09.json)
separates real headless saves from source-free renders and incomplete native
interaction. Sparse-generated INSERT was outside the earlier service checkpoint;
the later GUI record separately checks omitted INSERT after witnessed Number DROP.
