# Native SELECT definition replacement

The native ACE 16 constructor can replace a qualified existing local-table SELECT
without allocating a new QueryDef. It retains the name, native ID, DateCreate,
properties and unrelated records, and writes the caller's explicit DateUpdate.
Ordered declarations, projections, predicates, grouping/HAVING, sorting and
selection modifiers remain inert native metadata. The engine does not parse or
evaluate SQL.

## Candidate and recoverable plan

`SelectQueryReplacementDefinition::capture` and
`NativeImage::prepare_select_query_replacement` produce a separate immutable
candidate with complete BEFORE/AFTER bytes and actual source identities.
The private consuming replacement effect cannot be constructed from arbitrary
bytes or converted from a creation capability.

`NativeImage::plan_recoverable_select_query_replacement` returns a distinct
`RecoverableNativeSelectQueryReplacementPlan`. Its TCQR0001/profile-1 semantic
original binds the full BEFORE digest, retained query identity, actual source
TDEF/field identities, complete declaration and explicit update DATE. A shared
data codec preserves the existing TCQC3 wire format and creation identity rules;
the two operations retain nominal originals, errors and reconstruction paths.

Decoded originals are data. Full borrowed frame validation precedes owned
allocation. Requalification reconstructs through the actual native replacement
factory and compares complete expected images under separate native/proof pools.
No failed TCQE/TCQC decoder or native plan is retried as another family.

## Checked recovery

The consuming plan prepares the checked V3 expected-image protocol on explicit
caller-owned durable resources. The caller must pair the encoded semantic
original with that journal through the actual opaque-intent envelope; a raw V3
journal does not persist TCQR by itself.

Cold qualification checks complete BEFORE binding, freshly reconstructs the same
query/source/field identities and whole AFTER, then retains the same CheckedV3
owner for recovery or settled confirmation. Journal-only builds decode the data
but refuse native reconstruction before target or journal effects. These are
native capabilities. Normal adapter/Runtime/GUI existing-query Save now consumes
them through the separate service below.

## Normal Save services

`ReviewQuerySql` and the existing consuming save worker now positively select
TCQE expression replacement or a distinct TCQR full-definition plan. No failed
native plan or original decoder is retried as the other family. The wider route
can retain changed declarations, aliases, projections, predicates, grouping,
ordering and SELECT modifiers within its actual source/serializer profile.
It captures DateUpdate once through the injected clock; native reconstruction
and recovery retain that exact fact.

Offline staging requalifies the immutable source under separate native/proof
allowances. ACK and complete-image guarded reopen retain the actual existing
query identity before publication, with no Created receipt or new UI tab.
Source changes, failed saves and failed reopen preserve authoring input and
terminal worker custody. SQL and saved Design use the same service; they do not
encode native fragments. Canonical restored observations remain separate from
exact authored original/proposed SQL and its revision.

The [combined checkpoint](../../../tests/results/queries/query-save-update-protected-native-2026-11-15.json)
records actual Runtime and headless Desktop full-definition Save/reopen/Run,
strict checks and feature combinations. It retains the initial fixture-only
Runtime failure and the separate passing corrective run; the earlier native
checkpoint below remains evidence for its captured scope.

## Source and verification scope

Admission retains the qualified unencoded ACE 16 source certificate: direct
unindexed system DATA, known target SELECT roles and applicable property/program
checks. Unsupported indexes, opaque query properties, broader stored shapes and
older profiles remain refused. External Memo storage uses the shared native
placement/ownership proof; general map-window/global allocation growth remains
unfinished.

The [15 November recovery checkpoint](../../../tests/results/queries/querydef-select-replacement-recovery-2026-11-15.json)
records 2,290 native and 361 adapter passes, with 263 native and one adapter existing
ignores. Seven new constructive/data cases cover independent literal framing,
complete raw images, DateCreate/native-ID preservation, real pending/mixed grown
EOF, committed and settled V3 states, invalid originals/foreign AFTERs and resource
failures. Four cases run in the actual journal-only configuration, including
UnsupportedSource without effects. Strict lint, minimal/creation/journal/combined
builds and Rustdoc pass.

This checkpoint starts from short existing expressions, including a genuine
chained replacement. Its captured scope does not establish cumulative external
history, the later host Save workflow, filesystem power-loss behavior or
Windows/Access interaction. Those remain separate qualification obligations.

## Complete SELECT/UPDATE candidates

`QueryDefinitionReplacementDefinition` captures either a complete SELECT or UPDATE
body with explicit DateUpdate. The separate native candidate factory binds the
existing target and preserves its signed native ID, name, DateCreate, properties
and unrelated bytes. Only the exact body/family and modification-date scope may
change. Its target parameter guard shares native tag interpretation with original
decoding; unknown selected metadata refuses without tightening unrelated stored
UPDATE preservation. The existing SELECT-only operation remains separate.

The adapter's `prepare_saved_query_definition_replacement_candidate` compares the
authored original with actual native metadata, uses shared paid declaration lowering,
then reconstructs the complete AFTER model and verifies identity and semantic
parameters. Unknown functions and unresolved assignment targets remain inert
syntax. No query input is bound or executed. The source observer is metadata only
and captures neither DateUpdate nor a plan.

The [candidate checkpoint](../../../tests/results/queries/query-definition-replacement-candidate-2026-11-15.json)
retains full raw-image comparisons for all three family transitions, cumulative
Memo history and independent proof controls. It records the failed baseline,
focused assertion corrections, passing replacement regressions and full UI checks,
and separate actual SELECT Save refresh tests. Candidates are non-journalable;
TCQR2 recovery and normal existing-UPDATE Save remain unfinished. Indexed sources,
older native profiles and Windows/Access interaction parity remain separate work.
