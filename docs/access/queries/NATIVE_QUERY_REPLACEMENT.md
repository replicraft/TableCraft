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
native capabilities; normal adapter/Runtime/GUI existing-query Save is still
being integrated.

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
chained replacement. It does not qualify old external-to-external history, normal
host Save, filesystem power-loss behavior or Windows/Access interaction.
