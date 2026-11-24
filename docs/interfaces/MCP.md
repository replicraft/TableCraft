# Local MCP host and retained direction

`apps/tablecraft-mcp` is a local stdio application using the official `rmcp` SDK,
Tokio transport and Schemars-derived input schemas. It adapts the same
`tablecraft-runtime` document, builder, review, save and recovery services as the
desktop. It imports neither desktop nor egui and implements no native write
planner. Its format/operation limits remain those of the shared runtime.

```sh
cargo run --release -p tablecraft-mcp -- --root /absolute/path/to/databases
```

This invocation is read-only. Grant only the write families needed by a trusted
local client at process startup:

| Flag | New authority |
| --- | --- |
| `--allow-data-write` | Apply reviewed row edits and INSERT/UPDATE/DELETE queries |
| `--allow-schema-write` | Create a database; apply reviewed table, field, index, schema-SQL and database-option edits |
| `--allow-application-write` | Apply reviewed QueryDef creation/copies, saved-query SQL or literal-expression edits |
| `--allow-maintenance` | Start checked recovery from a reserved native journal |

Tool discovery filters physical write operations using the same immutable grants
checked by the session actor. Reviews remain inert and may be inspected without a
write grant; a review handle is not permission to apply it. Tool arguments cannot
enable a grant. Cancel/recover/release/acknowledge and read-only continuations still
require their actual retained operation owner. These local process grants do not
implement remote principals, persistent changeset authorization or desktop IPC.

Configure an MCP client to launch that executable with these arguments. Standard
output contains only MCP protocol messages. This is an explicitly invoked local
host, without HTTP transport, remote authentication, project scripting or VBA.
The required root scopes filesystem arguments; they must be absolute and their
canonical target (or existing parent for new files) must be inside it. Canonical
paths are passed to the runtime. This is not an operating-system sandbox against
another process concurrently replacing filesystem ancestors; native publication
and exclusive-session checks still apply.

## Current service workflow

`tools/list` advertises exact input schemas generated from typed Rust requests.
The same request types validate arguments before dispatch, borrowing input text.
Unknown fields, wrong types and fabricated capability payloads are refused.
One dedicated session thread serializes calls; blocking native services do not
run on Tokio's transport thread. Input is bounded by the SDK's 16 MiB line limit
and a separate 8 MiB tool-argument limit. Logical result JSON is capped at 4 MiB
before the SDK allocates its escaped text fallback; oversized results return an
explicit output-limit error without truncated records or payload diagnostics.
Each process owns one document session.

1. `open_database` takes `path` and optional `password`. Its catalog contains the
   actual document revision, local/system table facts and saved-query identities.
2. `read_rows`/`describe_table` use that revision. `inspect_query` returns an opaque
   inspected query ID for read execution, reviewed INSERT/UPDATE/DELETE or schema SQL.
3. `begin_edit`/`begin_insert` return native drafts. Review literal inputs with
   `review_edit`/`review_insert`; deletion uses `review_delete`. NULL and omitted
   insertion fields remain distinct. Display text never becomes automatic input.
4. Each review returns a `review_id` and matching `apply_operation`. Apply consumes
   the retained sealed capability; JSON cannot supply a native plan. A failed
   worker start retains the capability. The runtime rechecks source drift and
   actual source eligibility before writes. The journal location derives from
   the reviewed source; callers cannot redirect it through an ignored argument.
5. Poll `save_status` with its returned `save_id`. Cancellation is cooperative.
   Recovery/release use the retained owner and return a new actor ID. Acknowledge
   the actual terminal report; schema/query/settings saves reopen using their
   retained complete-image witness before publishing a replacement catalog.
   A failed guarded reopen retains that same witness for explicit retry.

The host exposes qualified table creation/rename/deletion, field
addition/rename/deletion, reviewed QueryDef creation/copies, saved-query SQL
and literal-expression editing, Name
AutoCorrect options, action queries, blank database creation and checked restart
recovery. These are bounded implementations, not arbitrary DDL or general Access
compatibility. Table deletion currently requires a qualified empty source.
Find/Replace retains an actual runtime occurrence under an opaque `find_id`;
replacement creates an ordinary edit draft and follows the same review/apply flow.
Filtered/sorted Find retains its real view for continuation and replacement.
Formatted Find requires explicit locale/date/time/currency options; it does not
infer query collation or edit syntax from display preferences. Filter, sort and
totals tools use actual runtime handles. Visual query tools import/build/rebuild
the shared checked model against native metadata; execution remains explicit.

### Reviewed schema SQL and indexes

`review_schema_sql` takes the current `document_revision`, an actual inspected
`query_id` and optional typed `parameters`. It invokes Runtime's existing
`ReviewParameterizedSchemaSql`: empty-input DDL and explicitly parameterized
SELECT INTO retain their own operation/source/type guards. Reviews may be
prepared without a write grant; inspection and review do not start a native save.

The operation-specific result contains an inert `review_id`, `apply_operation`
and actual native facts. Apply consumes only the session's retained capability:

| Reviewed operation | Consuming tool |
| --- | --- |
| CREATE TABLE or populated SELECT INTO | `apply_table_creation` |
| DROP TABLE | `apply_table_drop` |
| ALTER TABLE ADD COLUMN | `apply_field_addition` |
| ALTER TABLE DROP COLUMN | `apply_field_drop` |
| CREATE INDEX | `apply_index_creation` |
| DROP INDEX | `apply_index_drop` |

Every tool in this table requires the trusted startup `--allow-schema-write`
grant, including SELECT INTO's atomic schema-plus-selected-rows operation. The
client cannot enable it with JSON flags. These capabilities do not authorize
arbitrary row actions or a different apply operation. Wrong-operation requests
preserve the issued review; a refused worker start retains its actual returned
owner. Native constraints, required programs and current source/profile limits
remain authoritative.

SQL ADD reports `origin.kind: sql_binary` with explicit `max_binary_bytes`, or
`sql_unadorned` with its scalar type, Text capacity or Decimal parameters.
This does not invent a gallery declaration. The existing `review_field_addition`
endpoint remains Gallery-only, and direct `review_table_drop` still requires its
actual `inspect_table_drop` admission. SQL DROP uses the independently issued
schema statement target. SQL-created tables have no Design draft revision;
SELECT INTO reports actual inserted rows separately from field count. Index
creation reports `indexed_rows` as source population, not a changed-row count.

Poll the existing save owner and acknowledge its actual terminal outcome. Index
apply uses the real Runtime `SaveWorker` and its index-specific receipt classifier
and immutable reopen witness, as table/field operations use theirs. Complete
expected AFTER verification precedes catalog publication; a failed read retains
that acknowledged witness for explicit retry and never repeats the write. No
native plan, expected bytes, physical scope or capability can be supplied in JSON.

These tools expose the shared [schema service](../application/RUNTIME.md#reviewed-sql-schema-statements),
not general DDL compatibility. Binary ADD and historical NULL reads do not qualify
non-NULL Binary INSERT/UPDATE or other row profiles. Independent Session/Actor
acceptance is recorded in the
[schema-SQL checkpoint](../../tests/results/queries/mcp-schema-sql-workflows-2026-11-24.json):
112 MCP tests, three real stdio tests and strict eight-package Clippy pass at the
captured source. Backend/native admission and native Windows/Access parity remain
separate from protocol integration.

### QueryDef creation and stored copies

`review_query_creation` accepts the current `document_revision`, a caller-owned
`draft_revision`, authored `sql` and a new `destination`. An optional `source`
contains the actual saved-query `object_id` and `name`; it binds the origin while
preserving the supplied dirty SQL. It never substitutes the stored body.
`review_stored_query_copy` instead takes the current revision, saved `object_id`,
`name` and destination, reconstructing the actual stored definition. It accepts
no authored SQL override.

Both return an inert `review_id` and `apply_operation`. Their common facts include
the captured DATE bits, actual new native ID, destination and origin. They do not
repeat the caller's SQL payload or invent a scalar alias/value for local queries.
`apply_query_creation` consumes only that issued review and requires
`--allow-application-write`. It uses the existing Runtime save actor, Created-only
receipt and complete-image/native-ID guarded reopen. Poll and acknowledge it
through the normal save workflow above. A failed guarded read keeps the same
acknowledged witness; retrying acknowledgement repeats the read, not the write.

The shared [native source and declaration restrictions](../access/queries/NATIVE_QUERY_CREATION.md)
still apply. Normal creation and full-definition replacement have positively
qualified source-free signed-LONG, local field/wildcard SELECT, UPDATE, DELETE
and direct-local relational SELECT routes. Clauses, declared parameters and join
forms retain each serializer's exact restrictions. Qualified local computed projections use their clause-bearing SELECT serializers;
named/external-source persistence and broader QueryDef forms remain unfinished. Existing-definition Save uses the same actual Runtime TCQR4 owner and
full-image/native-identity guarded reopening; saving never executes the query.
Unknown raw originals, replacement bytes, paths, journals, clock/identity
overrides and overwrite flags are rejected. Query-design import/build tools
remain model services; a draft handle alone does not contain retained SQL or
authorize saving.

The [MCP creation checkpoint](../../tests/results/queries/mcp-query-creation-workflows-2026-11-14.json)
records strict checks and 86 unit/acceptance plus two stdio passes at `910df7746`.
Eight new cases cover allocation-preserving input transfer, wire closure, actual
save/copy/full images and Run, permission separation, stale handles, source-change
custody and guarded-read retry. The initial test compilation failure is retained.
These are local macOS/headless checks, not native Windows/Access qualification.

### Query-design draft round trips

The typed transport retains `operation` (select/update/delete), UPDATE assignment
text and DELETE-specific `delete_target_mode` (global/explicit),
`delete_distinct_row`, and each column's `delete_role` (from/where). Emitted drafts
retain these fields so importing and rebuilding cannot erase target intent.
Optional defaults preserve existing SELECT/UPDATE requests; the shared builder
still validates complete models and never turns an empty Explicit target list
into Global. The [DELETE checkpoint](../../tests/results/queries/query-design-delete-workflows-2026-11-24.json)
records actual transport round trips. No native capability or execution follows
from constructing this JSON.

`describe_query_design`, `import_query_design`, `build_query_design` and
`rebuild_query_design` use the same metadata-only Runtime design services as the
desktop. Build/import do not run SQL, change a saved QueryDef or acquire a native
save capability. Execute the resulting SQL through the separate inspected read
workflow with its actual document revision and typed inputs.

`describe_query_design` accepts exactly one source selector: the existing `table`
name, or saved `object_id` (decimal string) plus exact `name`, under the current
`document_revision`. It echoes the verified `source` with `kind: table` or
`kind: saved_query`. `available: true` carries complete ordered `metadata`;
`available: false` carries `reason: unsupported`, `parameters` or
`needs_schema_discovery`. These are source-bound shape restrictions, not success
with empty fields. Operational failures remain tool errors. Description neither
executes a query nor replaces an existing design handle.

Saved sources use the actual static read contracts, including qualified SELECT,
UNION and fixed-heading crosstabs. Direct/transitive parameters and headings that
need execution-phase discovery stay unavailable. Build/import resolve the same
logical saved names and preserve output spelling/order without opening stored
providers or scanning records. A metadata result does not authorize native
QueryDef Save or data writes; those keep their separate permission, source and
consuming review requirements.

Column `alias` remains separate output-name data in the returned/supplied draft.
Import → change that field → Build → explicit inspected Run uses the same checked
builder and native metadata as the desktop Field row. The protocol does not parse
`Alias: operand` itself, infer a source from the alias or acquire write authority.
Typed field expressions retain their actual `source_id` and field name; changing
an alias does not replace those facts or discard other draft declarations.

The returned draft includes `predicate_sql`, `totals`, per-column `total` and
`parameters_sql`. The predicate is its canonical SELECT modifier spelling, such
as `DISTINCT TOP 25 PERCENT`; empty means All. Omitted `predicate_sql` also means
All for existing clients. The builder's strict SQL owner parses this field and
rejects extra statements, clauses, zero counts and invalid percentages. Import
and returned-draft Build preserve the actual predicate without an opaque handle
or frontend SQL grammar. These facts describe model transport, not native save
eligibility. The [Return checkpoint](../../tests/results/queries/query-design-return-workflows-2026-11-15.json)
records 89 MCP unit/acceptance and two stdio passes, including actual Session
predicate round trips and malformed/comment-tail refusal without native effects.
Total roles use `group_by`, `sum`, `avg`, `min`, `max`, `count`, `first`, `last`,
`expression` and `where`. Omitted `totals` retains false; an omitted/null column
role retains `group_by`. Where columns must already be hidden and unsorted;
inputs do not implicitly change Show or Sort. The model preserves record-filter
versus HAVING ownership and refuses unrepresentable cross-phase alternatives.

`parameters_sql` contains the complete canonical `PARAMETERS ...;` header, or an
empty string. For example, `PARAMETERS [Minimum] LONG;` preserves an actual typed
declaration; it is not a prompt value or a second query. Omitted/null declaration
text retains an empty declaration list. The builders owner's strict SQL parser
and formatter validate the header, refusing extra statements, malformed types
and duplicate declarations. MCP implements no SQL type grammar and infers no
declarations from field names. Admitted import results can be supplied directly
to `build_query_design` without dropping typed declarations or Totals roles;
the optional opaque rebuild handle retains those same owned facts.

Qualified SELECT grouping, aggregates and HAVING are represented by that shared
model. Unsupported imports preserve existing state; design support does not
expand execution, write permissions or native source eligibility. These services
remain separate from datasheet Totals computation and general saved-query CRUD.

### Per-run read-query allowances

`run_query` and `run_saved_query` accept an optional `options` object. Missing or
null options, blocks and fields retain the shared runtime defaults. Overrides
are captured by that one read command; they do not change later requests,
inspected query/object identities, source permissions or native write limits.
Action-query review tools reject this read-only `options` field.

The object can override `snapshot_rows`, `batch_rows`, and the independent
`native`, `execution`, `comparison` and `presentation` pools. Each pool can supply
`bytes`, `rows` and `steps`. These are cumulative allocation/work allowances,
not resident-memory measurements. Runtime constructors validate every override
before database dispatch; invalid limits are refused rather than clamped.

| Pool | Default bytes | Default rows | Default steps |
| --- | ---: | ---: | ---: |
| Native | `u64::MAX` | `u64::MAX` | `u64::MAX` |
| Execution | `u64::MAX` | `u64::MAX` | `u64::MAX` |
| Comparison | `u64::MAX` | 0 | `u64::MAX` |
| Presentation | `u64::MAX` | 0 | `u64::MAX` |

The complete-table snapshot defaults to `u32::MAX` rows with 256-row fetches.
Explicit snapshot and batch row allowances accept positive `u32` values. Pool
bytes and steps accept positive `u64` values; native/execution rows must be
positive and comparison/presentation rows must remain zero. These are request
and accounting representations. Actual validated rows grow under the selected
cumulative allowances; a large requested row count does not preallocate that
many rows. Increasing one allowance does not increase another or qualify unsupported
SQL, native types, indexes or file formats. The MCP's separate 4 MiB logical
result cap still applies.

For a larger supported read, an existing valid run request can include:

```json
{
  "options": {
    "snapshot_rows": 200000,
    "native": {"bytes": 268435456, "rows": 200000, "steps": 100000000},
    "execution": {"bytes": 268435456, "rows": 1000000, "steps": 100000000},
    "comparison": {"bytes": 268435456, "steps": 100000000}
  }
}
```

The run still requires its actual current document revision and inspected query
ID, or the exact published saved-query object ID and name. No source path,
collation substitution, capability grant or caller-authored plan can be supplied
through these controls.

Blank creation uses `create_database`, `creation_status`,
`acknowledge_creation`, then `open_created_database` with the real creation ID.
Existing destinations are never overwritten. `review_table_creation` consumes a
checked headless table draft and retains the native capability only after the
runtime qualifies it.

`review_field_addition` accepts the existing `number` and `short_text` requests,
plus `currency`, `yes_no`, `large_integer` and `date_time`. Number requests can
select `number_size` (`byte`, `integer`, `long_integer`, `single`, `double`,
`decimal` or `replication_id`); Decimal accepts validated `precision` and `scale`.
Short Text retains native `max_utf16_units` and `unicode_compression`. These
requests use the gallery's type-default policy; they cannot supply executable
default expressions or edit Required. `inspect_field_addition` publishes
`typed_declarations` for individually eligible default configurations, bound to
the current document revision. Advice cannot construct a write capability;
review checks the actual chosen declaration, name and source again.

Save and creation reports remain owned until acknowledged. Losing a client or a
response does not prove rollback. Unknown source outcomes block further edits.
Review/query/find handles are session-local, revocable and superseded by current
state; they are not durable identifiers or permission grants.

`session_status` discovers real save/creation owner IDs after a lost response.
SDK request cancellation revokes queued work or active read publication, and an
interrupted read requires explicit reopening. It never silently cancels an
accepted native save or creation; resolve those through their actual status and
explicit cancellation/recovery tools. Cancelled guarded reopening retains the
same accepted witness and report for retry.

After an acknowledged INSERT failure, `retry_insert` can only verify the retained
complete original image and issue a fresh insertion draft. It never replays old
inputs or a consumed review. `discard_insert_retry` drops that advisory context.
Unknown source images remain refresh-required; an actual uncertain or observed
committed save chain cannot gain original-retry permission.

`inspect_field_rename` returns `name_profile` as either
`{"kind":"same_width_ascii","original_units":N}` or
`{"kind":"fitted_ascii","original_units":N}`, or `null` when unsupported.
The retained `same_width_ascii_utf16_units` field is non-null only for the actual
same-width policy; fitted support does not silently reinterpret that restriction.
Fitted proposals still require a fresh consuming review, available native space,
unchanged source revision and the same schema-write grant at Apply.

An exact unchanged field-rename review follows desktop's no-save path. Apply
returns an `operation_id` and checked read-only reopen facts, without a journal,
`save_id` or fabricated saved receipt. Failed/cancelled verification retains the
same witness for `retry_unchanged_field_rename` or explicit
`discard_unchanged_field_rename`. Case-only changes still use the actual native
save path. The initial apply requires the schema grant in either case.

The remaining sections describe future agent services, not capabilities supplied
by this host merely because tools are discoverable.

## Architecture proposal: current status

The broader agent-development design remains the target. Existing one-operation
reviews are not a dependency-aware multi-object changeset implementation.

| Milestone | Implemented boundary | Remaining work |
| --- | --- | --- |
| MCP-0: local host | Official SDK, stdio, tool discovery, structured session status and cooperative read cancellation | Desktop attachment is a separate mode |
| MCP-1: inspection | Local table/field metadata, stored collections and supported saved queries | Broader object definitions, relationships, indexes and dependency discovery through shared services |
| MCP-2: reads | Bounded shared-runtime query execution; structured display cells with independent NULL/Boolean facts | A lossless typed scalar export contract; display text is not a stored value or edit input |
| MCP-3: capability checks | Actual source-specific inspection and native admission for implemented operations | A complete application compatibility/dependency report |
| MCP-4: editing | Consuming single-operation reviews, literal inputs, original-image insertion continuation and retained save/recovery owners | Canonical semantic diffs, digest-bound authorization and dependency-aware multi-object staging |
| MCP-5: application objects | No form/report authoring or previews supplied by the tool list | Working definition, rendering and application-scenario services |
| MCP-6: desktop attachment | Not implemented | Authorized local IPC sharing the desktop's real session, pending edits and owners |
| MCP-7: remote/project work | Not implemented | Authenticated remote transport; SQLite/native-project implementation remains paused |

The proposed `tablecraft-edit` boundary stays module-first in runtime until
working reusable planning justifies extraction. Physical transactions, locks and
recovery remain in ACE; shared editing does not create cross-object atomicity.
The [changeset contract](../architecture/APPLICATION_CHANGESETS.md) identifies a
concrete field-rename impact/diff slice and its unsupported-dependency refusals.

The executable remains at the requested `apps/tablecraft-mcp` location. A reusable
`crates/interfaces/` adapter is a possible later extraction for an actual second
host, such as desktop-attached IPC. Creating that package now would not supply
attachment, authorization or shared session ownership. The existing separate
app already keeps SDK and transport dependencies out of normal desktop/CLI builds.

Desktop attachment must use the desktop's authorized application session; opening
a second standalone writer to emulate attachment is not equivalent. Future
resources/prompts, Tasks, subscriptions, persistent handles and remote principals
need their own ownership, expiry, permission and lifecycle contracts. SDK support
for those primitives does not mean this host advertises or implements them.

## Service mapping

| MCP surface | TableCraft direction |
| --- | --- |
| Tools | Typed discovery/design, bounded queries, changesets, validation, previews and migrations |
| Resources | Project-scoped manifests, schemas/capabilities, dependencies, definitions and supported API/schema documentation |
| Prompts | Discoverable guided CRUD/report/schema-review/Access-modernization workflows, independent of LLM provider |
| Structured output | Typed results, stable IDs/revisions, semantic diffs, actual check results, compatibility and recovery status |
| Optional Tasks extension | Long-running conversion/import/test/render jobs mapped to owned durable application jobs |
| Negotiated subscriptions | Authorized resource/job changes with bounded delivery and revocation behavior |

Capability/resource/tool names in the proposal are illustrative. Define versioned
schemas with the actual service implementation. A resource URI or job/changeset
handle is not authorization; check principal/project ownership and current policy
on every use. Avoid names as durable object identity. Include compatibility status
in open/operation results so every host obeys the same write/execution gates.

The suggested `tablecraft mcp serve --project ...` spelling remains planned; use
the separate local executable above. Normal CLI/query/engine builds remain free
of MCP transport dependencies. Remote HTTP follows later authentication,
origin/transport review and project authorization; local access is not permission
to run arbitrary scripts or export all data. Reserve stdout for protocol data.

## Verified protocol baseline

Reviewed 18 October 2026: the official [2026-07-28 specification](https://modelcontextprotocol.io/specification/2026-07-28)
describes stateless requests, per-request capability negotiation, tools/resources/
prompts and opt-in extensions. The [Rust SDK](https://github.com/modelcontextprotocol/rust-sdk)
documents support for this version and prior versions. Negotiate actual support;
do not assume every peer implements the same version or extension.

The [Tasks extension](https://tasks.extensions.modelcontextprotocol.io/) provides
job polling/input/progress/cancellation mechanisms; persistence/recovery of an
application job remains TableCraft's responsibility. Cancellation acknowledges
intent and is cooperative: the job may still commit or finish. Return its actual
terminal/uncertain outcome rather than asserting rollback. Keep explicit owned
handles across requests; connection reuse does not establish user/project identity.
TableCraft's policy requires authorization beyond possessing an opaque handle.

Tool annotations and prompt text do not enforce security. Apply
[shared capabilities](../features/AGENT_NATIVE.md#authorization-and-bounded-access)
to tools, resources, prompts, artifacts and job results. Data remains untrusted
content, separate from instructions and permission grants. Validate with
[deterministic service scenarios](../../tests/reports/reading/APPLICATION_SCENARIOS.md) before
claiming tool-level application authoring, not by increasing a tool count.
