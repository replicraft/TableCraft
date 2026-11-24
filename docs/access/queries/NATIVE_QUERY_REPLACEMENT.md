# Native query definition replacement

Qualified ACE 16 replacement retains an existing QueryDef's name, signed native
ID, DateCreate, properties and unrelated records. The caller supplies DateUpdate
once. Query declarations remain inert metadata: native replacement neither parses
SQL nor runs the query.

## Candidate and recoverable plan

`QueryDefinitionReplacementDefinition` owns a source-free signed-LONG constant,
local SELECT, UPDATE or DELETE declaration. `prepare_query_body_replacement`
returns the distinct non-journalable `NativeQueryBodyReplacementCandidate` with
complete BEFORE/candidate bytes. Constant bodies retain genuine absence of a
source ID/TDEF; table bodies retain their actual metadata-bound source and field
identities. No creation capability or arbitrary AFTER bytes can construct a save.

`plan_recoverable_query_body_replacement` returns the nominal
`RecoverableNativeQueryBodyReplacementPlan`. Its TCQR0003/profile-3 original binds
the complete BEFORE digest, retained query identity, actual optional source facts,
complete declaration and captured DATE. Borrowed whole-frame validation precedes
owned allocation. Shared SELECT/UPDATE/DELETE payload codecs retain their distinct
framing and identity rules; the constant declaration uses its real owned data.

The original SELECT-only TCQR1 and SELECT/UPDATE TCQR2 factories, originals and
recovery remain separate closed contracts. Their decoders do not acquire the new
body language. Exact TCQR3 decoding is terminal before older generic TCQR
handling; malformed data never retries another decoder or native writer.

## Relational selected definitions and TCQR4

`QueryRelationalReplacementDefinition` owns ordinary Constant/SELECT/UPDATE/DELETE
or direct-local relational SELECT declaration data. The distinct candidate remains
inert; `plan_recoverable_query_relational_replacement` constructs its normal plan
from the actual native image and declaration, without accepting a candidate or
arbitrary AFTER. Selected local joins retain explicit source occurrences, endpoint
bindings and representable native forest order. Named/external source bodies and
broader serializer shapes remain unsupported.

The closed TCQR0004 envelope selects exactly one shared data grammar. Source-free,
single-source and relational source facts remain distinct; no fake table identity
represents absence. Complete frame validation precedes owned payload allocation.
The complete BEFORE binding precedes fresh construction, retained query/source
identity checks and complete AFTER comparison. Its qualified recovery returns the
same existing checked V3 owner. TCQR1–3 and TCQC decoders retain their own closed
languages; malformed frames never retry another family. Journal-only builds can
decode inert data but refuse native reconstruction before durable effects.

The [relational Save checkpoint](../../../tests/results/queries/relational-query-save-workflows-2026-11-24.json)
records raw image/frame oracles, Memo and cold recovery, actual headless Desktop
Design and MCP review/save/reopen/Run, and typed no-create/permission safeguards.
It separates full-suite evidence, failed assertions and passing focused corrections.

## Inert QueryDef preservation candidates

`prepare_query_body_preservation` returns a distinct
`NativeQueryBodyPreservationCandidate` for an otherwise qualified ACE 16 source
containing additional stored QueryDef families. Exact catalog flags and one
matching native Type record are required for SELECT, crosstab, DELETE, UPDATE,
append, make-table, DDL, pass-through and UNION. Missing or duplicate Type records,
unknown families/attributes and broken catalog ownership refuse admission.

Unselected query expressions, parameters, remote-source tokens and joined DELETE
records remain inert raw/Memo data. They are neither bound nor executed. The
selected constant, local SELECT, UPDATE or DELETE still passes its complete
binder. Catalog properties/programs, physical ownership and the full protected
byte complement retain their existing checks.

This candidate has no conversion to an original, plan, effect or recovery
capability. Normal Save and cold recovery construct their authority separately
through the shared native factory described below. Older files, encoded/indexed
system storage and broader selected bodies remain separate compatibility work. The [preservation and action checkpoint](../../../tests/results/queries/query-design-delete-actions-preservation-2026-11-24.json)
records the independent complete-image and tamper tests.

## Checked recovery

The consuming plan prepares the checked V3 expected-image protocol on explicit
caller-owned durable resources. The encoded original belongs in the actual
opaque-intent envelope; a raw V3 journal does not persist it by itself.

Initial TCQR3 planning and cold reconstruction share one consuming native parts
factory. Source qualification is selected from the actual captured BEFORE: an
additional known query family, a joined DELETE bystander or a multiple-table
DELETE bystander chooses the exact known-family preservation profile. Other
sources retain the existing complete-body profile, including its accepted
SELECT and joined UPDATE metadata. A failed qualifier never selects another
profile, and no caller or decoded payload supplies the choice. Catalog programs,
physical ownership and the strict selected-body binder remain authoritative.

Cold qualification verifies complete BEFORE binding, reconstructs through this
same factory and compares the complete expected AFTER under
separate native/proof pools. It retains the same CheckedV3 owner for recovery or
settled confirmation. Pending, grown mixed, committed and settled states have
independent observations. Journal-only builds decode data and refuse native
reconstruction before target or namespace effects.

## Normal Save services

The Access adapter compares the supplied original model with fresh native metadata,
lowers the proposed declaration through shared syntax owners, prepares the actual
recoverable plan, then reconstructs and compares the complete AFTER model and
identity. Unknown functions and assignment expressions remain inert syntax.

`ReviewQuerySql` retains the genuine expression-only route first. Other admitted
full-definition edits use one TCQR4 route, selected positively rather than by
retrying failed plans. Metadata-only eligibility captures no DATE or capability;
the real full-definition review captures DateUpdate once. Stage, recovery and
reopen reuse that fact.

Offline staging requalifies the immutable source under exclusive ownership and
separate cumulative native/proof allowances. The existing consuming save worker
returns a query-only receipt, with no table schema or affected-row counts.
Acknowledgement and complete-image guarded reopen precede publication of the
actual existing identity and body kind. Failed saves and reopens retain authored
text, epoch, parked owners and terminal worker custody. SQL View and saved Design
share this service; hosts do not encode native fragments. Saving never runs an
action or grants row-write permission.

## Source and verification scope

Current admission is retained, unencoded ACE 16/subversion 0 with qualified direct
unindexed system storage and applicable property/program checks. Selected roles,
parameters, flags and payloads must be recognized; unknown unrelated metadata
remains protected literally. The shared dense/Memo placement and complete-image
proof preserve query ID/name/DateCreate and the entire protected complement.
Older, encoded and indexed write profiles, broader serializers and QueryDef
rename/drop remain unfinished. No native Windows/Access parity is inferred.

The [candidate checkpoint](../../../tests/results/queries/query-body-replacement-candidates-2026-11-24.json)
records separate native/adapter candidate acceptance. The
[normal Save checkpoint](../../../tests/results/queries/query-body-save-workflows-2026-11-24.json)
records all sixteen Runtime transitions, actual Desktop/MCP Save and guarded
publication, complete independent images, typed source refusal, recovery and
journal/minimal feature checks. Full batches, targeted corrections and failed
attempts retain their exact sources; filtered targets are not new test passes.

Earlier [SELECT recovery](../../../tests/results/queries/querydef-select-replacement-recovery-2026-11-15.json),
[full SELECT Save](../../../tests/results/queries/query-save-update-protected-native-2026-11-15.json)
and [SELECT/UPDATE Save](../../../tests/results/queries/query-definition-save-workflows-2026-11-23.json)
records remain evidence for their captured operations and sources. Headless tests
do not establish native Access interaction or filesystem power-loss behavior.

The [mixed-source normal Save checkpoint](../../../tests/results/queries/query-body-preservation-save-recovery-2026-11-24.json)
records actual Runtime Save, cold reconstruction, independent complete-image
preservation, source selection and no-effect corruption checks. New Query Save
and Save As use their distinct [creation services](NATIVE_QUERY_CREATION.md#normal-creation-over-mixed-querydefs),
which independently qualify mixed bystanders through their own native factories.
