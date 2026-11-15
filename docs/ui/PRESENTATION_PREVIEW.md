# Presentation preview

## Parameter prompt footer — 15 November 2026

The shared parameter dialog now uses equal-width OK/Cancel buttons, expanding
both for translated labels. The directly opened Microsoft parameter-dialog image
shows the corresponding footer composition; its application version, platform
and scale are unknown. No exact screenshot pixel size or default-key behavior is
inferred. Explicit NULL, VALUE type selection and validation remain unchanged.

The [source-pinned record](../../tests/results/queries/parameter-footer-surfaces-2026-11-15.json)
passes strict UI/testkit checks, 21 existing parameter tests and two independent
raw replacement-fixture tests. Four normal-host English/German light/dark frames
were rendered and directly reviewed at 1280×820 logical/pixel dimensions, scale 1,
on macOS 14.7.2 ARM64 with requested Metal. Actual adapter metadata is not exported.
The initial sandbox adapter failure remains recorded separately from the passing
windowless local-GPU run. No native application windows opened.

These inert VALUE-parameter previews qualify footer presentation only. Actual
saved UPDATE Run retains its separate behavioral checkpoint; Access SQL View,
UPDATE warning/default, ACK and restored-SQL reference captures are unavailable.


## Query Field aliases — 13 November 2026

The existing `query-design-totals` scene now displays the actual retained
`CustomerCount: CustomerID` Field prefix. Four English/German light/dark frames
were rendered and directly viewed in normal presentation at 1280 × 820 logical
and pixel dimensions, scale 1×, on macOS 14.7.2 ARM64. The release offscreen WGPU
renderer requested Metal; actual adapter metadata is not exported. No native
application window was opened.

The alias, separate Table identity, complete contextual Ribbon, source/grid split
and role/criteria controls remain readable. The source card intentionally scrolls
and partially clips its last field. Menus are closed. The retained city-dob image
supplies the Field-prefix/source/grid reference; it supplies neither native
dark/German styling nor the current Ribbon or cancellation behavior.

The [field-authoring checkpoint](../../tests/results/queries/qbe-field-authoring-workflows-2026-11-13.json)
pins all four frames under `.cache/ui-previews/query-design-aliases/metal-headless/`,
their logs, source hashes and direct-view observations. Headless interaction
checks separately cover Cancel, resource refusal and native-save refresh. These
frames do not establish those behaviors or native Windows/Access parity.

## Query-design Totals — 12 November 2026

The source-free `query-design-totals` scene was rendered and directly viewed
headlessly in English/German light/dark, using normal presentation at 1280 × 820
logical/pixel dimensions and scale 1×. macOS 14.7.2 ARM64 ran the release WGPU
renderer with requested Metal and Windows input emulation; actual adapter/device
metadata is not exported. No native application window was opened.

The ruled source/grid split, Group By/Count/Where cells, explicit Where Show/sort
disabling, contextual Ribbon and translated labels fit the viewport. Popup menus
were closed and are not visually qualified. The Field row still hides the
retained CustomerCount alias; this is an observed correction item, not finished
presentation polish. The actual retained city-dob/city-or-dob references were
reopened; neither establishes Total-row/menu, dark or localized native parity.

The [checkpoint](../../tests/results/queries/qbe-totals-workflows-2026-11-12.json)
pins all four PNGs, their direct-view observations, the renderer and source.
Frames remain under `.cache/ui-previews/query-design-totals/metal-headless/`.
The sandbox attempt found no GPU adapter and is retained separately from the
successful offscreen run. These images do not establish database execution;
actual prompt, Run, cancellation and source-preservation checks are recorded
separately in that checkpoint.

## Boolean initial-record presentation — 10 November 2026

The existing `initial-table-draft` scene with
`TABLECRAFT_PREVIEW_INITIAL_EDIT=boolean` was rendered and directly inspected
headlessly in English light/dark at 1280 × 820 logical points, scale 1×.
Rendering used macOS 14.7.2 ARM64, WGPU and Windows input emulation; GPU adapter
identity was not captured. The checked field remains centered, with separate
input-mode and Click to Add affordances, complete Ribbon and visible footer.
The local frames are
`.cache/ui-previews/boolean-native-limits/en-US-light-initial-table-draft-initial-boolean.png`
and the corresponding `en-US-dark` frame.

These are source-free initial-record previews. Saved native checkbox gestures
and reviewed saves have separate headless interaction tests; these images do
not establish those behaviors or Windows/Access parity. No native application
window was opened. The retained Access datasheet reference and its limitations
are recorded in [the desktop contract](DESKTOP.md#native-yesno-display-controls).

## Read-query limits — 9 November 2026

`TABLECRAFT_PREVIEW_QUERY_LIMITS=true` with the `query` scene opens the actual
shared preferences widget with explicit source-free example values. It creates
no runtime budget, source, query result or native permission. Other workflow
preview switches remain mutually exclusive.

```sh
TABLECRAFT_PREVIEW_HOST=normal TABLECRAFT_PREVIEW_SCENE=query \
TABLECRAFT_PREVIEW_QUERY_LIMITS=true TABLECRAFT_PREVIEW_THEME=dark \
TABLECRAFT_PREVIEW_DIR=.cache/ui-previews/query-limits \
cargo run -p tablecraft-ui --example render_preview
```

Four frames were rendered and directly inspected headlessly on macOS 14.7.2
ARM64 through WGPU, with Windows input emulation and 1× scale: English light/dark
at 1280 × 820, Russian dark at 640 × 480, and Japanese light at 860 × 640 logical
points. GPU adapter identity was not captured. Fields, headings and footer
decisions remain visible; the compact translated dialog fits its viewport.
The corresponding widget tests check host acknowledgement/rejection, retained
results/SQL, cancellation and compact decision containment.

There is no retained Access capture for this resource-preferences dialog; it is
a TableCraft adaptation. The published Query Setup reference was reopened to
check the surrounding native distinction, not to claim these controls exist in
Access. No native app window was opened, and these frames establish no database
execution or native Access parity.

## Ownership regression — 9 November 2026

Headless-only verification was reinstated after the brief native review. The
[clone ownership record](../../tests/results/general/clone-ownership-audit-2026-11-09.json)
includes directly inspected light/dark initial Table Design description frames
at 1280 × 820 logical points/1×. The actual widgets preserve authored Unicode
descriptions across Design/Datasheet transitions after locale and edit-buffer
borrowing changes. Rendering used macOS 14.7.2 ARM64, WGPU and Windows input
emulation; GPU adapter identity was not captured. These source-free frames open
no native window and qualify no database write or Windows/Access parity.

## Saved-field deletion — 9 November 2026

`TABLECRAFT_PREVIEW_FIELD_DROP` accepts `confirmation`, `inspecting`,
`source-refused`, `pending`, `close` and `review`; `none` retains ordinary
presentation. Use the datasheet scene and no other workflow preview setting.
These source-free shared-widget scenarios contain no native capability, file
open, save worker or completed deletion.

The [evidence record](../../tests/results/schema/saved-field-drop-gui-2026-11-09.json)
pins sixteen directly inspected frames: all six modes in English light/dark at
1280 × 800 logical points/1×; Russian dark close at 640 × 480/2×; Japanese light
confirmation, Chinese dark pending and German light refusal at 860 × 640/1×.
Rendering used macOS 14.7.2 ARM64, WGPU and Windows input emulation; adapter
identity was not captured. Assertions cover modal containment, exact targets,
retained stored data and complete decisions. Ordinary confirmation offers Yes/No;
Retry belongs to refused, interrupted or failed inspection.

```sh
TABLECRAFT_PREVIEW_HOST=normal TABLECRAFT_PREVIEW_SCENE=datasheet \
TABLECRAFT_PREVIEW_FIELD_DROP=confirmation TABLECRAFT_PREVIEW_LOCALE=en-US \
TABLECRAFT_PREVIEW_THEME=dark TABLECRAFT_PREVIEW_WIDTH=1280 \
TABLECRAFT_PREVIEW_HEIGHT=800 TABLECRAFT_PREVIEW_SCALE=1 \
TABLECRAFT_PREVIEW_DIR=.cache/ui-previews/field-drop \
cargo run -p tablecraft-ui --example render_preview
```


## Explicit database Options — 8 November 2026

`TABLECRAFT_PREVIEW_DATABASE_OPTIONS` accepts `general`, `unknown`, `refused`,
`close`, `review` and `returned` with the existing datasheet scene and exclusive
workflow setting. `none` retains ordinary presentation. These are source-free
illustrations through actual shared state/widgets: they create no database,
native capability, SaveWorker, journal or full-image witness.

The [Options evidence record](../../tests/results/general/database-options-workflows-2026-11-08.json)
pins nineteen directly reviewed frames: every mode in English light/dark at
1280 × 820 logical points/1×; German dark General/refused/close/returned at
1000 × 720/1.25×; and Japanese light unknown/review/returned at 1100 × 760/1×.
Rendering used macOS 14.7.2 ARM64, WGPU and Windows input emulation. GPU adapter
identity was not captured. Final four Return images replace superseded Return
frames after stale observations, duplicate errors and ambiguous Close labels
were corrected. Earlier failed layout assertions and images remain separate.

The renderer checks actual modal containment, selected category, complete labels,
disabled commands and retained warning facts. General and Current Database panes
have explicit vertical geometry; the fixed footer Close remains outside the pane
scroll. Return displays the known saved outcome and failed-read warning, keeps
mutations blocked, and distinguishes Hide details from closing the dialog.

The retained Windows Access Account capture was reopened at 1920 × 1097 pixels
inside VirtualBox, with unknown display scale. It supports the File rail only.
No Options/Current Database/close-objects capture exists; these dialogs remain
uncaptured adaptations. No native app windows were opened, and offscreen results
do not establish Access save behavior or platform visual parity.

## Saved-query SQL editor and close states — 8 November 2026

The existing offscreen renderer now accepts `TABLECRAFT_PREVIEW_SAVED_SQL` with
`TABLECRAFT_PREVIEW_SCENE=saved-query`. These scenarios seed source-free SQL and
an example-only host availability fact; they open no database, issue no native
capability and perform no save. `TABLECRAFT_PREVIEW_HOST=normal` selects normal
presentation gates while retaining the resource-free synthetic host.

```sh
TABLECRAFT_PREVIEW_HOST=normal TABLECRAFT_PREVIEW_SCENE=saved-query \
TABLECRAFT_PREVIEW_SAVED_SQL=dirty TABLECRAFT_PREVIEW_LOCALE=en-US \
TABLECRAFT_PREVIEW_THEME=light TABLECRAFT_PREVIEW_WIDTH=1280 \
TABLECRAFT_PREVIEW_HEIGHT=820 TABLECRAFT_PREVIEW_SCALE=1 \
TABLECRAFT_PREVIEW_DIR=.cache/ui-previews/saved-query-sql \
cargo run -p tablecraft-ui --example render_preview
```

The default `none` leaves the ordinary scene unchanged. `editor` shows the clean
editable definition; `dirty` shows exact proposed SQL and its unsaved notice;
`read-only` shows the original SQL with editing disabled. `close` shows the dirty
query's Save/Discard/Cancel confirmation. `close-unavailable` disables Save while
retaining Discard/Cancel; `close-stale` disables both Save and Discard while
retaining Cancel. Non-`none` modes require the single saved-query scene and cannot
be combined with another renderer interaction workflow. Output adds `-sql-MODE`
to the existing locale/theme/scene filename, before an optional scale suffix.

Seven final frames were rendered and visually reviewed on macOS 14.7.2 ARM64
through egui_kittest/wgpu with Windows input emulation. The graphics-adapter
identity was not captured. Dimensions below are logical points:

| Mode | Locale/theme | Size | Scale |
| --- | --- | --- | --- |
| dirty | en-US/light | 1280 × 820 | 1× |
| close | en-US/light | 1280 × 820 | 1× |
| dirty | de/dark | 900 × 580 | 1.25× |
| close | de/dark | 900 × 580 | 1.25× |
| read-only | ja/light | 1100 × 720 | 1× |
| close-unavailable | ru/dark | 900 × 580 | 1.25× |
| close-stale | en-US/dark | 900 × 580 | 1.25× |

The renderer checks exact SQL, edit eligibility, dirty state, modal button
availability and complete painting of its labels inside the modal/viewport.
Final captures include the corrected common left inset for the editor and empty
results notice. The [combined evidence record](../../tests/results/queries/saved-sql-options-workflows-2026-11-08.json)
separates these offscreen observations from the headless service/workflow gates;
private PNGs remain in ignored local cache.

The retained Windows Access Home capture was reopened for chrome comparison:
1920 × 1141 pixels inside VirtualBox, with unknown display scale. It informs the
full Ribbon, navigation and object-tab composition. As recorded in
[visual references](VISUAL_REFERENCES.md#sql-workspace-qualification--6-november-2026),
there is no corresponding Access SQL-editor, results or saved-query close capture.
The editor, unsaved notice and close confirmation remain TableCraft adaptations.
These frames establish neither native Access save interaction nor pixel parity;
no native app windows were opened.

### Save-status variants — 8 November 2026

The same `TABLECRAFT_PREVIEW_SAVED_SQL` setting additionally accepts eight
query-status modes. They use the shared typed state hooks and the actual dedicated
status modal, with illustrative identities and localized mock reports. No native
review, SaveWorker, database, journal or real read witness exists in this renderer.
The eight status cases below were rendered and visually inspected on macOS
14.7.2 ARM64, using the existing WGPU offscreen renderer and Windows input
emulation. The [save lifecycle record](../../tests/results/queries/query-save-rebind-2026-11-08.json)
pins actual images, sizes and scales. GPU adapter identity was not captured.
The earlier seven editor/close captures remain separate evidence.

`save-pending` shows cancellation during an illustrated native save;
`save-terminal` shows its acknowledgement control. `save-retained` enables
Recover/Release, while `save-diagnosis` exposes neither unavailable operation.
`save-reopen-failed` keeps the illustrated saved kind beside the read failure and
Retry/Return controls. `unchanged-reopening`, `unchanged-reopen-failed` and
`unchanged-cancelled` illustrate the separate read-only unchanged-review identity,
including cancellation and retry/return without a native save ID or Saved receipt.
These modes retain the existing scene, host, locale, theme, size, scale and
exclusive-workflow environment contract and the `-sql-MODE` filename suffix.

| Rendered mode | Locale/theme | Logical size | Scale |
| --- | --- | --- | --- |
| save-pending | en-US/light | 1280 × 820 | 1× |
| save-terminal | en-US/dark | 900 × 580 | 1.25× |
| save-retained | de/dark | 900 × 580 | 1.25× |
| save-diagnosis | ja/light | 1100 × 720 | 1× |
| save-reopen-failed | de/light | 1100 × 720 | 1× |
| unchanged-reopening | ru/dark | 900 × 580 | 1.25× |
| unchanged-reopen-failed | en-US/light | 1280 × 820 | 1× |
| unchanged-cancelled | ja/dark | 900 × 580 | 1.25× |

For example, replace `TABLECRAFT_PREVIEW_SAVED_SQL=dirty` in the command above
with `save-retained`, and choose the desired locale/theme/size/scale. Pending
spinners use bounded frame settling. The passing helper checks exact SQL,
target/draft/request/review/operation identity, stale identity refusal, modal
bounds and label painting, available controls and disabled background editing.
All reviewed text and controls fit. Narrow localized Ribbons retain horizontal
scrolling. The unchanged-read cancellation initially reused save-result waiting
text; all catalogs now use read-specific wording, and the Japanese cancellation
frame was rendered and inspected again after that correction.
These remain explicit offscreen adaptations: there is no corresponding Access
SQL-editor, query-close or save-status capture. The
[current save contract](DESKTOP.md#saving-an-existing-query-definition--8-november-2026)
separately describes the real reviewed save, acknowledgement, whole-file witness,
atomic preservation of other SQL drafts and formatting-only read-proof path.

## Persisted table naming — 8 November 2026

The [restricted rename workflow](../access/writes/TABLE_RENAME.md) has three
headless navigation cases and four connected desktop cases. An explicit
`TABLECRAFT_PREVIEW_TABLE_RENAME=true` renderer variant shows the naming editor
with closed object tabs; it never submits a native operation and adds no scene ID.
Two normal-host frames were inspected at 1× on macOS ARM64 with Windows input
emulation: en-US/light 1280 × 820 and en-US/dark 900 × 580. These are retained in
ignored `.cache/ui-previews/table-rename-20261108-final/`. The field spans the
available width and selects the existing name. No rename-specific Access capture
exists; the modal is an adaptation, not a native interaction or pixel-parity claim.

## Reviewed INSERT SELECT append — 8 November 2026

The existing three INSERT scene IDs now use a plausible synthetic SELECT append
with two records. No database, native capability or save worker exists in these
scenes. The scene inventory remains 107; the eight-locale/two-theme headless
matrix covers 1,712 combinations, not inspected exports of every combination.

Three normal-host offscreen review frames in ignored
`.cache/ui-previews/query-append-20261108/` were rendered and inspected on macOS
ARM64 with Windows input emulation:

| Locale/theme | Logical size | Scale |
| --- | --- | --- |
| en-US/light | 1280 × 820 | 1× |
| de/dark | 900 × 580 | 1.25× |
| ja/light | 900 × 580 | 2× |

Each shows two records to append, generic record confirmation, no matched-row
label, no-Undo text and visible Yes/No controls with No initially focused. Text
fits without clipping; compact localized Ribbons retain horizontal overflow.
There is no retained Access append-warning capture, so geometry and wording
remain adaptations rather than verified native Access interaction.

The initial expanded query help hid previous results in the existing long-error
900 × 580 test. Concise help in all eight locales restored the viewport without
changing its test or hiding controls. The unchanged regression and full 508-test
UI retry pass. Connected desktop tests preserve VALUES coverage and now exercise
SELECT counts zero/two, typed prompts, No/Yes, complete independent AFTER bytes
and fresh membership without duplicate append. Runtime and adapter tests retain
separate clock, source, assignment and native admission evidence. No native
windows or Access processes were launched. Cross-target compilation does not
establish execution or compatibility on another platform.

## Reviewed SQL INSERT VALUES — 8 November 2026

Three production-presentation scenes (`query-insert-review`, `query-insert-saving`
and `query-insert-result`) exercise the shared typed action owner with synthetic
counts and explicit mock outcomes. Earlier scene IDs remain unchanged. The
headless matrix covers 107 scenes across eight locales and two themes (1,712
combinations); this is execution/layout coverage, not 1,712 inspected image exports.

Six normal-host offscreen frames in ignored
`.cache/ui-previews/query-insert-20261108/` were rendered and inspected on macOS
ARM64 with Windows input emulation:

| Surface | Locale/theme | Logical size | Scale |
| --- | --- | --- | --- |
| INSERT review | en-US/light | 1280 × 820 | 1× |
| INSERT review | de/dark | 900 × 580 | 1.25× |
| INSERT review | ja/light | 900 × 580 | 2× |
| INSERT saving | en-US/dark | 1280 × 820 | 1× |
| INSERT mock result | de/dark | 900 × 580 | 1.25× |
| DELETE review regression | en-US/light | 1280 × 820 | 1× |

The append title, one record to append, explicit confirmation, no-Undo text and
Yes/No remain visible without clipping. No initially has focus. INSERT has no
matched-old-row label. Saving retains cancellation; the mock result explicitly
states no file was changed. DELETE retains its matched/deleted counts. Narrow
German/Japanese Ribbon layouts retain the horizontal overflow control.

No matching Access append-warning capture is retained, so warning geometry and
wording remain adaptations rather than verified Access interaction. The retained
compact parameter image was inspected during implementation but does not qualify
append-warning layout. See [SQL workspace](SQL_WORKSPACE.md#reviewed-local-action-queries).
The shared UI gate passes 508 tests; connected desktop/runtime gates pass 134 and
179 tests respectively, plus the runtime diagnostic integration. No native app
windows or Access processes were launched; cross-target compilation is separate
from platform execution and native Access qualification.

## Reviewed SQL DELETE and shared actions — 8 November 2026

The production presentation now shares one typed action owner for UPDATE and
DELETE. Three new resource-free scenes (`query-delete-review`,
`query-delete-saving`, `query-delete-result`) join the historical UPDATE scenes.
Scene IDs for earlier captures are unchanged. The headless scene test exercises
104 scenes across eight languages and two themes (1,664 combinations); this is
layout/execution coverage, not inspection of 1,664 image exports.

Six normal-host offscreen frames in ignored
`.cache/ui-previews/query-delete-20261108/` were rendered and inspected on macOS
ARM64 with Windows input emulation:

| Surface | Locale/theme | Logical size | Scale |
| --- | --- | --- | --- |
| DELETE review | en-US/light | 1280 × 820 | 1× |
| DELETE review | de/dark | 900 × 580 | 1.25× |
| DELETE review | ja/light | 900 × 580 | 2× |
| DELETE saving | en-US/dark | 1280 × 820 | 1× |
| DELETE mock result | de/dark | 900 × 580 | 1.25× |
| UPDATE review regression | en-US/light | 1280 × 820 | 1× |

Titles, matched/deleted counts, explicit confirmation, no-Undo text and Yes/No
remain visible without clipping. No initially has focus. Pending and terminal
frames retain their cancellation/acknowledgment controls; prior results remain
behind the modal. The actual retained compact Microsoft parameter image was
reopened during implementation. It does not establish DELETE warning geometry;
no matching Access warning capture is available. These warnings remain documented
adaptations, with behavior references in the [SQL workspace](SQL_WORKSPACE.md#reviewed-local-action-queries).

The shared UI gate passes 507 tests and desktop passes 133. Connected DELETE
checks exercise typed prompts, No, Yes, independent complete AFTER bytes, source
drift/release and fresh SQL-tab reopen without action replay. Runtime passes 175
plus its diagnostic test; adapter units pass 116. Strict affected-package lint,
minimal builds, Windows/Linux shared-library compilation and unsupported FreeBSD
runtime lint pass. Initial failures/corrected runs remain in `.cache/gui-delete-*`.
No native windows or Access processes were launched, and these observations do
not establish native Windows/Access parity.

## Reviewed SQL UPDATE — 8 November 2026

`query-update-review`, `query-update-saving` and `query-update-result` use the
production shared action state with synthetic counts, IDs and explicit mock
outcomes. No database file, runtime capability or save worker exists in these
scenes. The preview now has 101 scenes; the eight-language/two-theme matrix covers
1,616 combinations and retains the complete normal/synthetic Ribbon.

Six normal-host frames in ignored `.cache/ui-previews/query-update-20261108/`
were rendered and inspected offscreen on macOS ARM64 with Windows input emulation.
Review covers English light and Russian dark at 1280×820, 1×; German dark at
900×580 logical points, 1.25× (1125×725 pixels); and Japanese light at 900×580,
2× (1800×1160 pixels). Saving uses English light at 1280×820, 1×; the mock result
uses German dark at 900×580, 1.25×. Table/count labels, explicit confirmation,
no-Undo text and Yes/No are visible, with No initially focused. Pending and
terminal frames retain the shared cancellation/outcome controls. Prior results
remain visibly previous behind the modal, not replaced with fabricated action rows.

The actual cached Microsoft parameter prompt was reopened at 233×123 pixels,
unknown application build/platform/DPI. It does not establish UPDATE warning
layout. Microsoft's [update-query workflow](https://support.microsoft.com/en-us/access/create-and-run-an-update-query)
supplies confirmation/no-Undo behavior; no corresponding Access warning or SQL
workspace capture is retained. This warning/save presentation is a documented
adaptation. No native app windows or Access processes were launched.

The first full UI batch passed 501 of 503 tests. Two new assertions incorrectly
queried the table-data slot and plain labels without Fluent isolation; their
failures remain recorded. Corrected focused action/preview gates pass all seven
cases, covering the remaining two and all 503 UI cases across batch/follow-up.
A secondary preview assertion used the same wrong data slot and was also corrected.
Connected desktop tests independently cover No/no journal, actual confirmed save,
source-drift retention/release and fresh SQL-tab reopen without UPDATE replay.
Final gates pass 170 runtime and 130 desktop tests, strict affected-package lint,
renderer build, minimal-feature checks, formatting and dependency guards. Shared
UI/runtime libraries compile for Windows x64/ARM64, Intel macOS and Linux
x64/ARM64; those checks do not establish execution on those platforms.
Verification logs remain under ignored `.cache/gui-update-*20261108.log`.

## Scratch parameter acquisition — 8 November 2026

`scratch-inspecting` and `scratch-parameters` use the real shared acquisition
state and controls with fixed synthetic SQL/declarations and prior results.
No database, query evaluator or runtime capability is supplied by these scenes.
Synthetic confirmation reports the existing mock-only error instead of executing
SQL. Inspection Cancel releases staging while retaining the prior read-only data.
Normal and synthetic hosts render the complete existing Ribbon.

Six normal-host frames in ignored
`.cache/ui-previews/scratch-parameters-20261108/` were rendered and inspected using
macOS ARM64 with Windows input emulation. Acquisition covers English light and
Russian dark at 1280×820, 1×; German dark at 900×580 logical points, 1.25×
(1125×725 pixels); Japanese light at 900×580, 2× (1800×1160 pixels).
Inspection covers the corresponding English light/German dark sizes and scales.
The prior result, input labels, NULL control and OK/Cancel group remain visible;
inspection shows its own localized status and Cancel action.

The actual cached Microsoft parameter dialog was reopened at 233×123 pixels,
unknown application build/DPI, with the unchanged hash in the
[reference record](VISUAL_REFERENCES.md#published-dialog-references--5-november-2026).
It supports the compact label/input/OK/Cancel layout. Explicit NULL/type choices
are TableCraft profile extensions. The inspection status and SQL editor backdrop
have no corresponding retained Access capture; they remain adaptations. Dark
appearance and interaction are not native Access qualification.

The first offscreen inspection attempt did not settle because the new spinner
scene lacked its animation tag. Its failed log remains as
`en-US-light-scratch-inspecting-initial-animation-missing.log`; the corrected
renderer uses existing fixed-frame stepping. A focused scene/Cancel regression,
renderer build and strict lint pass after that correction. No native app windows
were opened.

## Shared parameter dialog — 7 November 2026

The existing saved-parameters scene now consumes the shared parameter models,
controls and staged prompt body. Its saved-target/publication/original-input
witness remains separate. No scratch prompt, native query write or new backend
action is activated by this extraction.

The actual cached Microsoft parameter dialog was reopened: 233×123 pixels,
application build/DPI unknown, SHA-256 unchanged from the
[reference record](VISUAL_REFERENCES.md#published-dialog-references--5-november-2026).
One label/input and the OK/Cancel grouping remain the reference; VALUE carrier
choices and explicit NULL are TableCraft profile extensions. Dark appearance and
native interaction remain separate qualification limits.

Four normal-host offscreen frames in ignored
`.cache/ui-previews/shared-parameter-prompt-20261107/` cover English light and
Russian dark at 1280×820, 1×; German dark at 900×580 logical points, 1.25×
(1125×725 pixels); and Japanese light at 900×580, 2× (1800×1160 pixels).
All four were rendered and inspected using macOS ARM64 with Windows input
emulation. No native app windows were opened.

Actual-widget tests retain input ordering, focus, popup behavior, button layout,
logical size guards and Unicode Undo/Redo. Three memory cases cover opening,
staging, refusal and Cancel release. If extreme retained-memory pressure prevents
even copying the current input, editing is disabled for that frame and Cancel
remains usable; idle alone does not report a rejected edit. This limit is explicit,
not a native Access resource-policy qualification.

## Legacy DATE display residue — 7 November 2026

`TABLECRAFT_PREVIEW_DATE_RESIDUE=seconds|fractional|raw` injects one independent
DATE bit golden and its faithfully decoded calendar into the existing Datasheet
scene's Registered cell. The fixture is resource-free; the flag does not hide
controls or grant a backend action. The renderer selects the corresponding actual
display preference and drags the real column divider to reveal the complete value.
It asserts that the column grows instead of painting a separate demonstration.

Four normal-host final frames in ignored
`.cache/ui-previews/date-residue-final-20261107/` cover English light seconds and
Raw, English dark Fractional and German dark seconds at 1280×820, 1× on macOS
ARM64 with Windows input emulation. The earlier frames under
`.cache/ui-previews/date-residue-20261107/` retain the default narrow column and
could not show the complete Raw/Fractional output; they are not complete visual
evidence for those values. No native application windows were opened.

The actual private Windows/VirtualBox Home/Datasheet capture was reopened at
1920×1141, unknown DPI. It shows date/time cells but does not establish binary
residue or arbitrary fractional rounding. The correction is the
[exact-bit display contract](DISPLAY_PREFERENCES.md#legacy-date-values-at-whole-seconds),
not a native Access rounding-parity claim. Raw/Fractional and stored bits remain
separately checked by independent goldens.

## Design draft-field deletion — 7 November 2026

`TABLECRAFT_PREVIEW_TABLE_COMMAND=design-delete-ready` authors two declarations
through the real shared widgets, selects Name's row and checks the enabled Delete
Rows command. `design-delete-field` then opens the existing draft confirmation
and checks its initially focused Cancel action. These use the existing table-ready
scenes, with no native database writes or runtime actions.

Six normal-host offscreen frames in ignored
`.cache/ui-previews/design-delete-20261107/` were rendered and inspected on macOS
ARM64 with Windows input emulation: English light command-ready and English dark
confirmation at 1280×820, 1×; Korean light command-ready and German dark
confirmation at 900×580 logical points, 1.25× (1125×725 pixels). English dark and
Japanese light pending-field frames also check that the Field Properties heading
stays centered while the new row is active, at those respective sizes/scales.
No native application windows were opened.

The actual retained 1920×1165 Windows/VirtualBox Design capture was reopened,
unknown DPI. It shows Delete Rows in Tools and the lower properties heading,
but no deletion confirmation or active keyboard state. The confirmation retains
TableCraft's explicit unsaved-field scope and Delete field/Cancel wording; it
is not a captured native Access dialog or evidence of persisted schema deletion.
The [documented Access workflow](https://support.microsoft.com/en-us/access/add-or-delete-a-column-in-a-datasheet)
provides the selected-row Delete Rows/Delete entry points. Dark styling,
confirmation layout and exact event timing retain their recorded qualification
limits.

## Existing-field activation in Design — 7 November 2026

`TABLECRAFT_PREVIEW_TABLE_COMMAND=design-existing-pending` authors a committed
Name field and a still-pending Score name through the actual inline controls.
`design-existing-selected` then clicks Name's actual row selector, asserts one
schema-revision advance, and observes its restored Field Size of 255. These
commands use the existing table-ready scenes and synthetic source facts; they
do not open a database or grant additional native write permissions.

Four normal-host offscreen frames in ignored
`.cache/ui-previews/design-activation-20261107/` were rendered and inspected on
macOS ARM64 with Windows input emulation: English dark pending and light selected
at 1280×820, 1×; Japanese light pending and German dark selected at 900×580
logical points, 1.25× (1125×725 pixels). Type cells retain their chevrons while
validation is pending; the chosen existing field regains its separate properties
pane after commit. The retained Windows/VirtualBox Design capture was reopened
for this work at 1920×1165, unknown DPI. It supplies the grid/pane arrangement,
not exact pending-input validation timing or dark styling. No native windows
were opened and no native Access interaction claim follows from these frames.

## Inline Table Design fields — 7 November 2026

The real blank Design row replaces the Design-only Add field gallery.
`TABLECRAFT_PREVIEW_TABLE_COMMAND=design-new-row` types an uncommitted name;
`design-type-menu` opens its actual type selector. Both accept the existing
`first-table-ready` and `additional-table-ready` scenes. The renderer asserts
the pending/disabled states and emits no native database actions. The existing
Datasheet gallery remains separate.

Five normal-host frames in ignored
`.cache/ui-previews/inline-design-final-20261107/` were rendered and inspected:
English light empty Design, English dark manual key and English light type list
at 1280×820, 1×; German dark pending row and Korean light type list at 900×580
logical points, 1.25× (1125×725 pixels). Rendering ran offscreen on macOS ARM64
with Windows input emulation. No native application windows were opened.
The flat popup shows implemented choices and disabled native choices, preserving
selected and hover highlighting. One ComboBox-owned scroll area bounds the list;
compact translated Ribbon overflow retains its existing horizontal scrolling.

The actual private Windows/VirtualBox Design capture was reopened and inspected
again: 1920×1165 pixels, unknown DPI. It establishes the upper Name/Type/Description
grid and separate lower properties pane. It does not establish the dropdown,
empty fresh Design, dark styling or exact Enter/Tab/Escape timing; those remain
explicit visual/interaction adaptations pending native comparison. Lookup Wizard
is a visible disabled workflow, not another implemented scalar type.

The earlier `.cache/ui-previews/inline-design-initial-20261107/` render is failed
exploratory evidence: a nested scroll area clipped the later type choices. It
was removed, and the existing full-button clipping assertion passes unchanged.
The final images are separate from those initial frames and do not qualify
native Access schema behavior or Windows/Linux execution.

## Populated-table Design and capacity — 7 November 2026

The three existing Design preview commands now also accept the
`additional-table-ready` scene. A fourth command,
`TABLECRAFT_PREVIEW_TABLE_COMMAND=design-keyless-only-prompt`, publishes synthetic
keyless-only source facts through the same UI setters: Create → Table stays
unavailable, Create → Table Design works, automatic-ID Yes is disabled, and No
remains enabled. It asserts the accessible disabled state and painted prompt.
These flags select resource-free preview facts; they do not hide controls in
the normal application or authorize backend actions.

Four normal-host offscreen frames in ignored
`.cache/ui-previews/mixed-design-20261107/` were inspected on macOS ARM64 with
Windows input emulation: English light manual key and English dark prompt at
1280×820, 1×; German light keyless-only prompt and Korean dark empty Design at
900×580 logical points, 1.25× (1125×725 pixels). Navigation retains the existing
Table1 while the draft is suggested as Table2. The German prompt visibly disables
Ja and focuses Nein; all three buttons fit. No native windows were opened.

The actual retained 1920×1165 Windows/VirtualBox Design image had already been
reopened for this feature; its DPI is unknown. It does not capture a capacity
refusal or this prompt, so those interactions and dark styling remain
adaptations. Native Access would not inherit TableCraft's current small bitmap
implementation ceiling. Actual saves, row retention, refusal/correction and
cold recovery are qualified separately from these images.

## Manual Table Design — 7 November 2026

`TABLECRAFT_PREVIEW_TABLE_COMMAND=create-design`, `design-key` and
`design-keyless-prompt` drive the real shared Create/Design widgets in the
`first-table-ready` scene. They assert an initially empty schema, an actual
second-field manual primary with its key marker and pressed Ribbon command, or
the explicit Yes/No/Cancel decision after table naming. The prompt must have a
painted title inside its clip rectangle; accessibility nodes alone are not
accepted as rendering evidence. No database save or runtime service is invoked.

Five normal-host frames under ignored
`.cache/ui-previews/manual-design-final-20261107/` were rendered windowlessly on
macOS ARM64 with Windows input emulation and inspected: English light empty
Design, English dark manual key and English light no-key prompt at 1280×820 and
1×; German light manual key and Korean dark prompt at 900×580 logical points,
1.25× (1125×725 pixels). Both translated prompts show all decision buttons;
compact Ribbon controls remain horizontally scrollable. The English prompt was
then regenerated and inspected after a wording correction under
`.cache/ui-previews/manual-design-final-text-20261107/`. The synthetic field
names Name and ActualKey are sample data, not untranslated interface labels.

The actual private Windows/VirtualBox Design capture at 1920×1165 was reopened;
its DPI is unknown. It shows an existing AutoNumber table with the separate
upper field grid and lower property sheet, not fresh empty Design or the no-key
prompt. Those surfaces and dark styling remain adaptations. The current Add
field gallery also differs from native inline blank-row authoring; this working
milestone does not claim complete Design-grid interaction parity.

The original `.cache/ui-previews/manual-design-20261107/` prompt frames painted
only the modal backdrop despite accessible controls. They remain failed evidence.
The corrected renderer waits through the modal placement/sizing pass and checks
actual paint before capture. Separate headless tests verify choices, keyboard
focus, stale witnesses, record identity and native save/reopen; images alone do
not establish those behaviors or native Access compatibility.

## Description authoring — 7 November 2026

`TABLECRAFT_PREVIEW_INITIAL_EDIT=design-description` drives the existing draft
widgets: add/name a Short Text field, retain a pending first record, enter Design
and edit both ordinary and generated-ID Description cells. It checks exact
accessible text, revision changes and the pending record across a Datasheet
round trip, then returns to Design. It opens neither a Save prompt nor a database.

Four normal-host frames were rendered and inspected under ignored
`.cache/ui-previews/descriptions-20261107/`: English light/dark at 1280×820 pixels
and 1×, German light/Korean dark at 900×580 logical points and 1.25×
(1125×725 pixels). Rendering was windowless on macOS ARM64 with Windows input
emulation. Both descriptions are visible in the upper grid. The synthetic
metadata `Generated identifier` and `  Résumé 日本語 Now()  ` are example data,
not untranslated interface messages. Compact Ribbons remain horizontally
scrollable; the lower property pane retains its independent scrolling.

The actual 1920×1165 Windows/VirtualBox Design capture was reopened; its display
scale is unknown. It establishes the upper Description column, separate property
sheet and help area. It shows an existing AutoNumber table with empty descriptions,
not a fresh manual Design workflow or editing keyboard behavior. Dark styling
and multiline-cell interaction remain adaptations; no native Access Enter/key
navigation parity is claimed. Generated-ID structure is still protected, and
Create → Table Design remains a separate unfinished workflow.

All 437 shared-UI tests pass, including the localized light/dark oversized-paste
and stale-witness cases. Native save/readback, recovery and first-row insertion
are separate service/engine evidence; offscreen frames do not establish them.

## Navigation Pane polish — 7 November 2026

Five final normal-host frames were rendered and inspected under ignored
`.cache/ui-previews/navigation-final-20261107/`. English light/dark additional-table
drafts use 1280×820 pixels at 1×; German light and Korean dark use 900×580 logical
points at 1.25× (1125×725 pixels). A fifth English dark Datasheet frame uses the
actual Collapse control, leaving the localized Expand button in a 24-point strip.
All rendering was windowless on macOS ARM64 with Windows input emulation.

The frames show left-aligned All Objects, compact category headings, no empty
Queries category and the shorter save instruction. Latin category text uses the
unmodified Selawik Bold face; regular CJK/emoji fallbacks remain regular. Compact
translated Ribbons retain horizontal scrolling. The renderer's
`TABLECRAFT_PREVIEW_NAVIGATION_COLLAPSED=true` option is restricted to Datasheet
and cannot combine with other interaction workflows.

The actual retained 1920×1141 Windows/VirtualBox Datasheet reference was reopened;
its scale is unknown. It supports the expanded pane composition. No collapsed
Navigation Pane or dark Access capture is retained, so those remain adaptations.
Earlier `navigation-polish-20261107` frames are superseded: they exposed a
centered All Objects heading before the corrected left-layout and painted
alignment assertion. The final five frames above were all inspected.

The accepted headless batch passes all 434 shared-UI and 111 desktop tests,
strict all-target/all-feature lint, and Windows x64/ARM64 runtime/desktop
compilation checks. Category expansion is independent for Tables and Queries;
keyboard/accessibility collapse and restore invalidate a pending object click
pair, preventing an unintended Open after restoring a group. Selection and typed
row identity remain intact. Initial selector failures and corrected results are
retained separately under `.cache/platform-refresh-*20261107.log`. None of these
checks establishes native Windows/Linux interaction, DPI or Access parity.

## Additional-table workflow — 7 November 2026

The resource-free `additional-table-ready` scene contains loaded `Table1`
metadata before invoking the real Create → Table control. Its revision-bound
synthetic availability fact illustrates presentation only; it grants no runtime
review, file lease or native save capability. The existing first-table scene
shares the same command path. `TABLECRAFT_PREVIEW_TABLE_COMMAND=create|save-name`
captures either the resulting draft or its Ctrl+S naming dialog and refuses
other scenes or combined interaction workflows.

Four normal-host frames were inspected under ignored
`.cache/ui-previews/add-table-20261107/`: English light draft and dark naming
dialog at 1280×820 pixels, plus German light naming and Korean dark draft at
900×580 logical points and 1.25× scale (1125×725 pixels). Rendering was windowless
on macOS ARM64 with Windows input emulation. The tab and dialog consistently
suggest `Table2`, while navigation retains `Table1`. Compact translated Ribbons
scroll horizontally without dropping commands.

An initial Korean capture failed because its translated Ribbon command and
navigation collapse button share the same label. The renderer now selects the
upper Ribbon command from the matching accessible buttons; the corrected frame
passes. This changes only the resource-free interaction selector.

The actual private datasheet reference, a 1920×1141 Windows/VirtualBox capture
with unknown scale, was reopened for the tab, navigation and grid composition.
It does not depict Create → Table or the Save As dialog. Their workflow follows
the [creation contract](DATABASE_CREATION.md); dialog styling and dark mode remain
adaptations rather than Access visual-parity evidence. Separate actual desktop
acceptance saves both schemas and rows, then uses a fresh host's query controls
to read `17` from `Table1` and the exact text `  Ada  ` from `Table2`. Rendering
does not establish those backend outcomes or native Windows/Access behavior.
All six preview tests pass, including all 96 scenes across the existing locale
and theme matrix. Strict runtime/shared-UI/desktop all-target/all-feature lint,
the focused fresh-host query scenario and all 882 formatter roots pass. The
initial selector failure and initial test event-ordering failure remain in their
separate ignored logs; corrected passes do not overwrite them.

## Number field sizes — 7 November 2026

`TABLECRAFT_PREVIEW_INITIAL_EDIT=design-number-size|design-decimal` adds and
names a Number field, retains raw pending record text `12.5`, then enters Design
through the actual View menu. Size mode leaves the seven-choice Field Size menu
open. Decimal mode selects Decimal, sets Precision 6 and Scale 2, and enters the
literal default `1.25`. Both modes use the existing source-free widget path,
require `initial-table-draft`, and remain exclusive with other preview interactions.
They supply no native save capability and never open a database.

Five normal-host frames were rendered and inspected windowlessly on macOS ARM64
with Windows input emulation. English light size-menu and English dark Decimal
use 1280×820 pixels at 1×. German light Decimal, Korean dark Decimal and Japanese
dark size-menu use 900×580 logical points at 1.25× (1125×725 pixels). Files and
render logs remain under ignored `.cache/ui-previews/initial-numbers-20261107/`.
The Decimal controls fit above the footer; the Japanese menu contains all seven
choices. Long explanatory content remains scrollable, and compact translated
Ribbons retain their horizontal scrolling rather than hiding commands.

The lower pane measures localized control heights, including actual input and
combo-box padding, while retaining an upper grid with its header, ID, ordinary
field and Add row. The unchanged compact interaction assertion covers all eight
languages, both themes and Short Text/Decimal properties. It caught an initial
Korean literal-control clipping error before the corrected frames were accepted.

The private 1920×1165 Windows/VirtualBox Design image was reopened; its display
scale is unknown. It establishes the upper grid, separate lower properties and
right help area. It shows AutoNumber properties, not the Number size menu or
Decimal controls. Those controls and dark styling remain documented adaptations,
not verified Access visual or interaction parity. Native save/reopen evidence
comes from the separate runtime and desktop acceptance tests.

The subsequent property-sheet pass adds contiguous ruled cells, left-aligned
labels, value controls filling the remaining column and a separate help divider.
Five revised frames with the same language/theme/size matrix were inspected under
`.cache/ui-previews/property-sheet-accepted-20261107/`. Earlier centered-label and
border-gap frames remain in `property-sheet-20261107/`; failed geometry logs are
retained separately. Row heights align to physical pixels. The paint regression
checks that controls occupy consecutive ruled cells, allowing input-frame insets
rather than incorrectly requiring widget bounds to touch. All 25 Design tests
and strict shared-UI all-target/all-feature lint pass. Parsing, raw input,
widget identity and save behavior are unchanged.

## Initial field-property authoring — 7 November 2026

`TABLECRAFT_PREVIEW_INITIAL_EDIT=design-properties|design-default` drives the
actual source-free widgets: add/name a Short Text field, enter a pending record,
switch to Design, set Field Size to 40, Required to Yes, Allow Zero Length to No
and a literal default to `Ada`. Default mode leaves the actual four-choice menu
open. Both modes require `initial-table-draft` and remain exclusive with other
preview interactions. They do not open a database or issue a native save.

Four accepted normal-host frames were rendered and inspected windowlessly on
macOS ARM64 with Windows input emulation. English light/dark use 1280×820 pixels
at 1×; German light/Japanese dark use 900×580 logical points at 1.25×
(1125×725 pixels). Accepted frames remain under ignored
`.cache/ui-previews/initial-properties-accepted-20261107/`.

The earlier `initial-properties-20261107/` frames exposed a clipped literal row
in compact layouts. The corrected split reserves an upper header/ID/field/Add
grid while allowing the lower pane's five active controls to fit. All eight
languages and both themes now check those controls below General and above the
footer, including a real multiline literal value. Unsupported property rows and
long help remain scrollable; foreground menus may overlay the footer. The literal
editor retains its native multiline accessibility role and exact raw line breaks.

The actual private 1920×1165 Windows/VirtualBox Table Design capture was reopened;
its scale is unknown. It establishes the upper grid, lower General/Lookup sheet
and right help area, but shows AutoNumber properties. It does not qualify these
Short Text widgets, constant-mode menu, unsaved-state behavior or dark theme.
Those remain documented TableCraft adaptations. The three connected desktop
workflows use real schema/row services; offscreen frames do not establish native
Windows/Linux execution or Access save/reopen parity.

## Initial-table Design view — 7 November 2026

`TABLECRAFT_PREVIEW_INITIAL_EDIT=design|design-type` creates and names a Short
Text field, enters raw `Ada`, switches through the actual View menu and selects
the field in Design view. Type mode opens the actual six-choice selector.
These source-free modes are restricted to `initial-table-draft` and exclusive
with other preview interactions. The inventory stays at 95 scenes; mock view
facts supply no native metadata, review capability or write permission.

Four accepted normal-host frames were rendered and inspected windowlessly on
macOS ARM64 with Windows input emulation. English light/dark use 1280×820 pixels
at 1×; German dark/Japanese light use 900×580 logical points at 1.25×
(1125×725 pixels). Frames remain under ignored
`.cache/ui-previews/initial-design-accepted-20261107/`.

The upper Field Name / Data Type / Description grid is clipped independently
from Field Properties and the footer. General/Lookup tabs and a right help area
remain separate. Blank ruled space has no fields, row identities or widgets.
Foreground type menus may overlay the lower pane without allowing grid painting
to do so. The earlier exploratory frames under `initial-design-20261107/` exposed
column rules and blank-row painting over the lower pane; they remain retained,
separate from the corrected frames. Paint checks inspect emitted clipped shapes
at both window sizes/themes and distinguish grid rules from the properties
pane's own divider. Compact layout checks cover all eight languages/both themes
at the desktop minimum of 900×580.

The actual 1920×1165 Windows/VirtualBox Table Design reference was reopened;
its display scale is unknown. It establishes the three-column grid, lower
General/Lookup sheet, right help and contextual Ribbon. No retained capture
establishes an unsaved type-change popup or dark theme. Those states, explicit
unavailable controls and the reviewed-save footer remain TableCraft adaptations.
Native Windows interaction and Access conversion/save parity remain unverified.

## Initial-field context commands — 7 November 2026

`TABLECRAFT_PREVIEW_INITIAL_EDIT=field-menu|delete-field` drives actual field
widgets in `initial-table-draft`: creates and names a Short Text field, types
`Ada`, focuses its ColumnHeader and opens the context menu with Shift+F10.
Delete mode chooses the real menu command and stops at confirmation. These modes
are exclusive with other preview interactions. The scene inventory stays at 95;
neither mode supplies a native handle, write permission or stored row.

Four normal-host frames were rendered and inspected windowlessly on macOS ARM64
with Windows input emulation. English light/dark menus use 1280×820 pixels at
1×; German dark/Japanese light confirmations use 900×580 logical points at
1.25× (1125×725 pixels). The menu keeps centered header names and separate
shortcut-menu semantics. Confirmation text wraps within the viewport, with
Cancel initially focused and both actions visible. Frames remain under ignored
`.cache/ui-previews/draft-field-correction-20261107/`.

The actual 1920×1141 Windows/VirtualBox Datasheet reference was reopened, with
unknown display scale. It contains no open field context menu or deletion
confirmation. Those states follow the documented workflow and remain explicit
TableCraft adaptations. The focused geometry test separately checks all eight
languages in both themes at 320×420 with a complete 64-unit Unicode field name.
Native Windows interaction and Access save/reopen comparison remain unverified.

## Retained row input and Yes/No controls — 7 November 2026

The resource-free `retained-insert-input` and `retained-insert-retry` scenes drive
actual review/save/failure/acknowledgment UI transitions. They retain original
Value, Omitted and NULL input, including hidden raw text. Retry eligibility is a
synthetic typed fact, never permission to open a file or write. The inventory is
now 95 scenes, or 1,520 scene/theme/language combinations. Read-only previews are
bounded, with explicit full-input copy buttons, a visible scrollbar and fixed
footer actions. Unknown outcomes disable retry while preserving copy/discard.

Six accepted normal-host frames were inspected from ignored
`.cache/ui-previews/retained-input-accepted-20261107/`: English retained input in
light/dark and checked/omitted Yes/No entry at 1280×820, 1×; German dark and
Japanese light retry views at 900×580, 1.25×. Rendering was windowless on macOS
with Windows input emulation. `TABLECRAFT_PREVIEW_INITIAL_EDIT=boolean` and
`boolean-omitted` exercise actual initial-table checkbox widgets. Geometry checks
center the checkbox across the complete column, separately from the mode control.

The retained 1920×1141 Windows/VirtualBox Datasheet reference establishes stored
checkbox placement; its scale is unrecorded. It contains no retained-error modal
or explicit omitted-input checkbox. Those states remain TableCraft adaptations,
not native Windows/Access interaction qualification. Earlier off-center checkbox
and floating-scrollbar frames remain separate exploratory evidence.

## Inline field names and unsaved first records — 7 November 2026

`TABLECRAFT_PREVIEW_INITIAL_EDIT=rename|record` drives actual widgets in
`initial-table-draft`: opens Click to Add, chooses Short Text and types a field
name. Record mode commits the header and types raw text into the new row. It
uses no native row handles, database or save worker. This flag is exclusive with
other preview interaction workflows; the scene inventory remains 93.

Four normal-host frames were rendered and inspected offscreen on macOS with
Windows input emulation. English light/dark header editing uses 1280×820 at 1×;
German dark/Japanese light row input uses 900×580 at 1.25×. The active header
editor stays in its column, raw row text remains visible, the ID displays (New),
and translated footer notes wrap above Save. Frames are retained under ignored
`.cache/ui-previews/initial-record-20261107/`.

The actual 1920×1141 Windows/VirtualBox Datasheet reference was reopened (scale
unrecorded). It establishes the dense grid, new-record placeholder and header
locations, but contains no active header-name edit or unsaved first-record
workflow. Those editing states remain documented adaptations, separate from
native Windows interaction or Access save qualification. The real desktop
headless acceptance separately saves and reopens a schema and first row, retains
invalid row input for correction and completes an original Close only after the
fresh row revision is loaded.

## Initial field gallery — 7 November 2026

`TABLECRAFT_PREVIEW_FIELD_GALLERY=true` opens the actual Click to Add header
menu in `initial-table-draft` through its accessibility action. It is restricted
to that scene and cannot combine with another preview focus workflow. The scene
remains source-free; it supplies neither a runtime save capability nor native
rows. The inventory stays at 93 scenes.

Four normal-host frames were rendered and inspected on macOS with Windows input
emulation: English light/dark at 1280×820, 1×; German dark and Japanese light
at 900×580, 1.25×. Final frames are under ignored
`.cache/ui-previews/field-gallery-accepted-20261107/`. The menu retains six working
choices and seven disabled advanced choices, with wrapped left-aligned captions
and a consistent icon gutter. A separate chevron gutter prevents the German
header caption from overlapping its dropdown arrow; the complete caption remains
accessible when visually truncated. Earlier centered/overlapping explorations
remain separately under the non-accepted field-gallery cache directories.

The actual private Datasheet reference was reopened at 1920×1141, Windows/
VirtualBox, scale unrecorded. It establishes the Click to Add header location but
contains no expanded menu. Expanded-menu grouping/order is a documented
TableCraft adaptation, not an exact captured Access reproduction or native
Windows interaction qualification. Five final headless gallery tests cover
working types, disabled actions, all eight languages in both themes, wide-schema
focus reveal and the German header bounds.

## Explicit first-table command — 7 November 2026

The `first-table-ready` scene shows a synthetic canonical-blank qualification
with no draft, user tables or rows. Create → Table uses the actual shared command
to open the existing `initial-table-draft` surface and focus Click to Add. The
scene supplies UI facts only; it cannot issue a runtime write grant. The inventory
now contains 93 scenes. Focused headless interaction checks cover command
availability, draft creation and parked SQL text. No new native window or
offscreen visual comparison was performed for this command-state addition.
Source-free Backstage pages hide Back while retaining Home and Escape navigation;
this is the requested adaptation, not a verified Access startup capture.

## Open-time recovery — 7 November 2026

The resource-free `restart-prompt` and `restart-result` scenes use the real File/
Open backdrop, captured-path presentation and neutral recovery result layout.
They construct no database, native row, edit draft or runtime owner. The result
uses the same localized current/last-completed outcome vocabulary as the host,
with representative recovered/rolled-back facts. The synthetic banner explicitly
says no database or journal is opened or changed; normal-host rendering omits it.

The actual retained Windows/VirtualBox datasheet reference was reopened at
1920×1141; display scale is unrecorded. It contains no recovery prompt. This
modal is a TableCraft adaptation, not a captured Access recovery layout. The
[recovery contract](RECOVERY.md) separates it from Microsoft's Compact and Repair.

Four normal-host frames were rendered and inspected offscreen on macOS, using
Windows input emulation: English light prompt/dark result at 1280×820, 1×;
German dark prompt/Japanese light result at 900×580, 1.25×. The prompt text wraps
within its bounds, Cancel has visible initial focus and translated actions remain
inside the viewport. Result details wrap within their bounded diagnostic region;
Copy details and Close remain visible. The macOS content renderer does not
qualify native Windows title controls or an actual OS window. Final frames are
under ignored `.cache/ui-previews/restart-accepted-20261107/`.

The initial sandbox renderer had no GPU adapter. Windowless rendering with local
GPU access succeeded; no native app window was opened. The full 347-test UI batch
passes, including all 92 scenes across eight languages and two themes. The first
sweep exposed a missing synthetic-banner key; the owning recovery catalog now
provides it in every locale. Actual native recovery behavior is covered separately
by runtime and desktop tests, not by these synthetic frames.

## Inline new-record presentation — 7 November 2026

The shared insertion draft now renders in the appended datasheet row instead of
the earlier all-fields draft dialog. Its existing generated-ID, omitted-field,
review and save fixtures remain synthetic presentation data, not native mutation
permissions. The field input-mode menu retains explicit Omitted/NULL/Value intent;
review and terminal save states retain their existing modal presentation.
Field labels, stale-draft status and keyboard help use the owning `insertion.ftl`
catalog in all eight locales.

The actual retained 1920×1141 Windows/VirtualBox datasheet image was reopened;
scale is unrecorded. Its appended asterisk row and aligned `(New)` AutoNumber
placeholder guide layout. No active input-mode menu or Review/Apply strip is
captured. These are interim TableCraft adaptations: Shift+Enter requests review,
and neither moving focus nor the preview host writes a file. Documented Access
keyboard behavior is linked in [the Ribbon contract](RIBBON.md#new-record-shortcut).
Field-local validation, native autosave and generated/default-value timing are
not established by this slice. The consolidated batch passes 340 shared UI tests
(including the 1,440 scene/language/theme combinations) and all 82 desktop tests.
The final eleven-case insertion follow-up also passes, including incompatible
same-revision columns, exact retained input and disabled review/apply.

Four normal-host generated-record frames were rendered and inspected offscreen
on macOS with Windows chrome emulation: English light/dark at 1280×820, 1×,
German dark and Japanese light at 900×580, 1.25×. The appended row is revealed,
its generated value and literal inputs align with their columns, and the active
header follows the pending field. Painted input-mode chevrons remain visible in
both themes. The translated help/actions remain in the viewport; compact Ribbons
retain horizontal scrolling. Frames are under
`.cache/ui-previews/inline-insert-20261107/`. No native window was opened and no
native Access interaction is qualified by these observations.

## Retained private recovery journal — 7 November 2026

The resource-free `edit-saved-retained-journal` scene extends the existing saved
cell-edit fixture. Its terminal message uses the same localized completion and
retained-private-journal strings as the desktop's typed receipt presentation;
its status notice is bound to the synthetic database's actual document revision.
It creates no file, journal, runtime receipt or backend capability. The ordinary
`save-saved` scene retains its earlier message and has no cleanup notice.

The actual private `Bildschirmfoto_2026-10-28_12-07-35.png` datasheet reference
was reopened headlessly: 1920×1141 Windows Access inside VirtualBox, display scale
unknown. Its bottom status bar has Datasheet View at the left and view/zoom
controls at the right. It has no retained-recovery-artifact message or offline
save dialog. The new notice and terminal message are explicitly TableCraft
adaptations; neither visual appearance nor the synthetic saved state establishes
Windows filesystem or native Access behavior.

A focused test passes for all eight locales in light/dark themes at
1280×820 logical pixels, checking the terminal/status text, missing-key
diagnostics, revision isolation and unchanged ordinary saved fixtures. Four
normal-host frames were rendered and inspected offscreen on macOS with Windows
chrome emulation: English light/dark at 1280×820, 1×, German dark and Japanese
light at 900×580, 1.25×. The terminal text wraps within the dialog, its Close
button remains visible, and the status notice remains within the viewport.
Compact Ribbons retain horizontal scrolling. No native window was opened.
The local frames are under
`.cache/ui-previews/windows-retained-journal-20261107/`.

## New-record keyboard intent — 7 November 2026

This earlier shortcut gate predates the inline-draft slice above; its passing
counts and connected observations retain that earlier scope.

Ctrl+Plus, or Command+Plus on macOS, opens the existing reviewed insertion
workflow from a currently rendered native cell, record selector or appended
New-row control. It does not add inline record editing. Current-pass focus
registration distinguishes those controls from document tabs and other chrome;
the shortcut is consumed before egui's application zoom handler.

Five focused interaction tests pass. They cover the three platform modifier
profiles, logical Plus and Shift+Equals, real held-key repeats, unchanged
application/datasheet zoom, unchanged rows, empty tables, stale targets and
text/modal/query/draft/tab ownership. Thirteen keyboard/Ribbon checks and five
pane-focus regressions also pass, including Copy's focus return and F6. The
connected desktop create/save/insert test now uses the actual keyboard route for
both ID-only inserts and observes persisted IDs 1 and 2 after reopening. Strict
UI/desktop lint passes. These are scoped headless observations, not a full UI
suite rerun or native Windows/Access keyboard qualification.

The retained datasheet capture was reopened; it shows the appended new row but
contains no active shortcut or keyboard-focus state. The documented Microsoft
shortcut and the macOS adaptation are recorded in the [Ribbon contract](RIBBON.md#new-record-shortcut).
No native app windows were opened and no new visual surface was introduced.

## Initial table Save As — 7 November 2026

The `initial-table-save-name` scene opens the shared naming workflow without a
file or runtime. It supplies an explicit synthetic save capability; confirmation
still dispatches only to the resource-free preview host. A normal host enables
Save only when its actual first-table persistence service is ready. The scene
inventory now contains 88 entries; earlier matrix counts retain their original
scope.

The name dialog uses a default `Table1`, a labelled Table name input and OK/Cancel.
Input is bounded to 64 UTF-16 units and oversized insertions are rejected whole.
An issued request owns its exact declaration snapshot, document/tab binding and
draft revision. Pending saves retain their name, original close intent and draft;
cancellation is a request until the host reports its actual outcome. Unknown
outcomes retain the pending owner and cannot silently enable a retry. Recover,
Release and Close controls follow the actual host-owned resource capabilities;
a released but unresolved acknowledgement leaves the draft blocked from saving.
That acknowledgement does not automatically approve a deferred close or replace
operation. Long progress details scroll separately from these controls. The UI
adopts a persisted table only after the host supplies actual guarded-reopen
metadata for the requested table.

Microsoft's [screen-reader table workflow](https://support.microsoft.com/en-gb/accessibility/access/use-a-screen-reader-to-create-tables-in-access-desktop-databases)
establishes Ctrl+S and first-save Save As with its default name; the
[table-creation guide](https://support.microsoft.com/en-us/access/create-a-table-and-add-fields)
specifies the Table Name and OK step. The retained captures contain no save-name
dialog, and an official-domain image search found no dialog capture. This compact
presentation is therefore a documented-workflow adaptation, not a verified native
dialog reproduction.

Eleven focused Save-dialog checks pass, including actual name input, Enter and
button confirmation, cancellation, retained recovery controls and exact request
binding. The wider UI batch passed 321 cases and the complete 1,408-combination
preview matrix; its one busy-dialog idle-wait failure passed after switching that
test to bounded frame rendering. The added Enter regression passed separately.
All 79 desktop checks pass, including same-file save/query, source drift,
cancellation, admission refusal and the original deferred file-open transition.

Normal-host offscreen frames were reviewed on macOS with Windows chrome emulation:
English light/dark at 1280×820 and 1×, German dark/Japanese light at 900×580 and
1.25×. The dialog stays within the compact viewport, its labels and actions remain
visible, and the surrounding draft remains inert. Artifacts are retained locally
under `.cache/ui-previews/initial-table-save-20261107/`. No native app windows were
opened; these frames do not establish native Access interaction or save parity.

## Initial unsaved table — 7 November 2026

The `initial-table-draft` scene renders a source-free `Table1` after blank
creation. The shared authoring model has an initial Increment AutoNumber primary
ID, stable draft-only field identities and explicit Short Text (255) / Long
Integer additions. The first Click to Add cell owns initial focus; decorative
empty grid rows have no record identity. Double-clicking an added field heading
opens its bounded name editor. Oversized insertions are rejected whole.

Draft objects have separate tabs and parked sessions. They are absent from native
catalogs, row pages and captured workspace layouts. Dirty drafts survive object
switches and require an explicit discard or cancel before closing or replacing
the database. Save remains visible but disabled with its current limitation;
record entry and native table persistence are not supplied by this preview.

The retained Table1 datasheet image was reopened: 1920×1141 Windows Access inside
VirtualBox, with the source scale unknown. Its table tab, headers, record selector
and trailing Click to Add informed this surface. It is an existing populated
table, not a captured initial unsaved table; initial-state focus and close rules
follow [Microsoft's documented workflow](https://support.microsoft.com/en-us/access/create-a-new-database).
The scene inventory now has 87 scenes. The full 1,392-combination preview matrix
and all 305 existing UI checks passed in the broader run. Six new draft cases
initially refused because their test helper retained startup Backstage; correcting
that setup to an opened-document state made all six pass separately. Production
admission was not weakened. Eight builder tests also pass, including three new
table-draft cases. This is headless evidence, not native Access interaction
qualification.

Offscreen review exposed separated decorative cell boxes and a clipped footer.
The final draft uses the existing datasheet background-rule painter, centered
headers and an explicitly reserved footer. Seven final draft checks pass,
including an accessible field-name input rejecting oversized replacement as a
whole. Strict selected lint and the renderer build pass. Final English light/dark
frames at 1280×820, 1× and German dark/Japanese light at 900×580, 1.25× were
opened and reviewed. The grid is continuous and the disabled Save footer remains
visible. Rendering used the local macOS GPU with Windows keyboard conventions;
no native application windows were opened. These frames do not qualify native
Access interactions, Windows launch or complete table-designer behavior.

## Ribbon keyboard focus — 7 November 2026

F10 enters the selected Ribbon tab. Tab arrows, Down, Ctrl+Left/Right,
Tab/Shift+Tab and Escape resolve only enabled current-pass responses. Temporary
strips and contextual tabs retain source/scope checks; child popups, Find and
IME input keep ownership. A one-shot comparison witness reveals a freshly
rendered focused control inside its actual scroll area, without requesting a
remembered widget ID. See the [keyboard contract](RIBBON.md#keyboard-navigation).

Six focused widget journeys passed, followed by all 298 UI tests and all 66
desktop tests. The UI gate includes the complete 85-scene × eight-locale ×
two-theme preview matrix. One later test-only journey passed separately: opening
a SQL object through real controls removes Table Fields, F10 selects the current
Home tab, and returning restores the original table buffer and selection. Strict
all-target UI/desktop lint passed again after this addition. Formatting and
documentation links pass. No database capability or registry dependency changed.

Earlier failures are retained in local logs: nested egui context reads caused
lock failures and were moved outside registry locks; compact control focus
needed scrolling during its own rendered pass. A Find test initially expected
Find What focus after also sending Tab. Diagnostics showed correct traversal to
Look In; the corrected test requires that exact owner and verifies F10 leaves it
there. Find initialization was not changed.

The actual retained Home capture was reopened. It contains no active keyboard
focus or KeyTips, so focus styling and traversal boundary choices remain
adaptations. Final offscreen review covered English light tab focus and dark
command focus at 1280×820, 1×, plus German dark command focus and Japanese light
tab focus at 900×580, 1.25×. Local macOS GPU rendering uses Windows keyboard
conventions and opens no native windows. Focus outlines are visible; narrow
translated strips retain horizontal overflow. Standalone Alt, letter KeyTips,
native keyboard/accessibility qualification remain open.

A subsequent headless regression fixes Table-view Copy from a temporary strip:
the complete clipboard value is retained and focus returns to the selected
rendered cell. Eight keyboard tests and seven Ribbon-display tests pass. Popup,
dialog, paste and backend-action ownership remain separate; query Copy and other
output-only commands are not qualified by this focused case.

The renderer accepts `TABLECRAFT_PREVIEW_RIBBON_FOCUS=tab` or `commands` for
these headless frames, separately from the F6 and Font-search workflows.

## Emoji outline fallback — 7 November 2026

The missing crab glyph found in the occurrence preview now renders through an
unmodified Noto Emoji 3.002 outline fallback. It precedes egui's older emoji faces
in both proportional and monospace families, while Selawik, the existing Latin
defaults and locale CJK order remain intact. Root assets retain the exact OFL,
immutable source revision, sizes and hashes; About exposes source/credit/license
in all eight locales. This is monochrome glyph support, not color emoji or full
native font/sequence parity.

Seven font/inventory checks pass, including raw font nonzero glyph IDs, actual
label/code-editor geometry, nonempty atlas ink and replacement-glyph controls.
One About check covers all eight locales; four catalog checks, eleven occurrence
checks and all 66 desktop tests pass. Strict UI/desktop all-target lint, formatting,
normal desktop and preview builds also pass. The complete 85-scene × eight-locale
× two-theme sweep passes all 1,360 combinations after the final font registration.
The font and notice bytes were independently rechecked against their recorded
SHA-256 values. No registry dependency or CLI notice change was needed.

Final offscreen review opened English light/dark occurrence frames and light
About at 1280×820, 1×, plus German dark Find at 900×580, 1.25×. The cell/input crab
is readable in the default frames; the compact dialog still covers the selected
cell, so its input/layout is the visible qualification there. Local macOS GPU
rendering uses Windows keyboard conventions and opens no native windows. No
retained Access capture establishes this emoji outline's appearance; it remains
an adaptation. Earlier missing-glyph frames remain retained as dated evidence.

## Exact Find occurrence paint — 6 November 2026

Current native Find receipts now supply a paint-only occurrence to the selected
datasheet cell. The overlay uses the existing galley and leaves its text, widget,
focus, accessibility value and full-value Copy unchanged. Source/publication,
filter, selection and option guards remain authoritative. UTF-16 conversion stays
inside the bounded original prefix; synthetic ellipses/badges and unrelated
carriers receive no highlight. See the [paint contract](FIND_REPLACE.md#display-the-occurrence).

The renderer omits an overlay when a boundary cuts a shaped glyph group, when
direction/control text lacks a proven logical mapping, or when the occurrence is
outside the displayed prefix. It retains ordinary cell selection in those cases.
The real-font regression requires an actual ligature/emoji continuation group;
partial and mixed-boundary spans paint nothing, while complete groups remain
eligible. HarfRust is consumed directly for the same direction inference used by
epaint, without loading fonts or reshaping text.

The final gate passed 11 focused occurrence checks, 37 datasheet cases, nine Find
cases and all 66 desktop cases; these selections overlap and are not summed.
The extended filtered Find journey follows `04` from 104 to 204, verifies exact
span/source membership and narrow paint, then checks selection/page invalidation
and unchanged original bytes. Strict all-target UI/desktop lint, dependency
boundaries and 27 boundary tests passed, along with formatting and documentation
links. An earlier batch sweep passed 85 scenes across eight locales and both
themes (1,360 combinations); the final bounded geometry corrections received
focused reruns rather than repeating that complete sweep. Earlier failed test
oracles and AX caption/paint geometry findings remain in local verification logs.

The retained Find dialog and Home/datasheet images were reopened. Neither shows
substring selection styling, so the overlay remains a visual adaptation. Final
light/dark offscreen frames cover English at 1280×820, 1× and German at 900×580,
1.25×, including a hidden match beyond the preview. Rendering uses the local
macOS GPU with Windows keyboard conventions. No native windows are opened or
controlled; no new search, replacement or database capability is introduced.

The preview exposed missing emoji fallback: the crab fixture currently renders
as a missing-glyph box. Its UTF-16 ownership and paint geometry pass headless
checks, but readable emoji rendering remains unfinished. Compact frames review
dialog/layout fit; the centered Find window covers the selected cell there, so
they do not establish compact overlay visibility. These visual gaps are retained
rather than treating the new preview scenes as full font/interaction qualification.
The subsequent [emoji fallback gate](#emoji-outline-fallback--7-november-2026)
resolves the crab missing-glyph case for the qualified monochrome profile.

## Scratch SQL result ownership — 6 November 2026

The shared SQL object now retains the submitted SQL with its completed result,
separately from the editable draft. Pending witnesses bind the request, SQL tab
and document revision; memory admission includes pending and parked text. A
failed, cancelled or refused run preserves earlier data and its origin. Explicit
SQL, Query Design and unknown origins prevent one view from borrowing another's
freshness witness. All eight query catalogs label matching, previous and
unassociated results. See the [working contract](SQL_WORKSPACE.md).

The focused gate passed 51 UI cases and all 66 desktop cases, including a real
worker journey that changes the draft before polling, then fails, cancels and
switches/closes tabs without losing the earlier result. Four SQL cases were
rerun after the final status-color refinement. Strict all-target UI/desktop
Clippy, formatting, dependency boundaries and documentation links passed. The
complete UI/workspace test suites were not repeated for this change.

Four offscreen frames were reviewed in light/dark themes: English at 1280×820,
1×, and German at 900×580, 1.25×, including a long diagnostic/SQL editor. Status,
Run and retained results remain visible. Rendering used the local macOS GPU with
Windows keyboard conventions and opened no native windows. No retained Access
capture shows SQL View or these status messages; their placement remains an
adaptation. The change adds no database execution capability or native Access
qualification.

## Datasheet accessibility structure — 6 November 2026

The shared datasheet now exposes explicit AccessKit Grid, Row, ColumnHeader and
GridCell containers around its existing value widgets. Record selectors retain
their RowHeader actions. Coordinates follow displayed order across pages rather
than physical record identity. Only rendered rows enter the tree, and a total
count is omitted while EOF is unknown or an empty page beyond EOF cannot prove
the relation length. New Column, insertion controls, totals and decorative rules
remain outside the stored record/field topology.

Two focused checks cover hierarchy, measured bounds, sparse sorted membership,
virtualization and empty/unknown counts. All 274 UI tests and 65 desktop tests
passed, as did strict all-target UI/desktop Clippy, formatting, dependency
boundaries and local documentation links. No database capability was added.

Rebuilt light/dark datasheet PNGs at 1280×820, 1× were opened and reviewed against
the retained Access Home/datasheet capture. Both PNGs are byte-identical to the
retained renderer's pre-change frames. Rendering used the local macOS GPU
offscreen with Windows keyboard conventions; no native windows were opened or
controlled. Dark styling remains an adaptation. This verifies renderer structure
and appearance, not native screen-reader behavior or Windows Access equivalence.

## Multi-row browser checks and headless verification — 6 November 2026

The user returned verification to headless mode after this review. Native window
interaction is suspended again; earlier observations below remain historical.

The normal macOS desktop opened the registered `Text-V2016-1.accdb` original
from the TextIndexFixture corpus, automatically displayed `TextIndexed`, and
read its second 100-row page. Selecting ID and applying Descending produced
999 first and a complete count of 1,000. Equals selected value then retained
only ID 999 and disabled Next. The Font popup also visibly focused its first
search field and filtered to Selawik after pasted input. These observations used
the existing 1280×820 logical window at 2× in dark mode; no database edits were
invoked. This is host interaction evidence, not a native Access comparison.

A separate public-runtime probe read both registered TextIndexFixture originals:
Jet 4 `Text-V2000-0.mdb` and ACE 16 `Text-V2016-1.accdb`. Each returned 1,000
ordered rows, ten rows for ID >= 990, and an empty page at offset 1,000. Their
registered source hashes remained unchanged. The review exposed an empty Next
page after an exact full final page. Runtime now requests one extra bounded row
and publishes at most 100, retaining checked EOF and refusing the entire buffer
if the extra row fails. Scalar Jet 4 and stored-calculation ACE 16 cases cover
100, 101 and 200 records, provenance, NULLs and unchanged bytes. The new cases
and existing stored/contents checks passed 13 tests. Cancellation guards remain;
cancellation specifically during the extra row was not independently exercised.
Strict all-target/all-feature runtime Clippy and focused formatting also passed.
See the [fixture provenance](../../tests/reports/reading/FIXTURES.md#null-only-index-predicate-inputs).

One headless desktop journey now composes the existing independent 205-row Jet 4
fixture with actual widgets: Selection filter, descending sort, the later
two-row page, complete-view Sum 10,506, independent SQL Count 205, table/schema
visits and return to the cached query result. It checks physical row ordinals,
filter ownership, retained totals and unchanged original bytes. It passed along
with all four existing Totals cases. The two Totals widget drivers have one
application-private test-support owner; no backend capability was added.
Strict all-target desktop Clippy, workspace formatting and local documentation
links also passed; the complete workspace test suite was not repeated.

## First real-file browser journey — 6 November 2026

A fresh normal desktop build, without `--mock`, opened a supplied private ACCDB
through startup → Open Other Files → pasted path → Open database. The catalog
and first local table were published automatically. The stored one-row page was
visible, an explicit two-column SELECT returned the expected stored row, and the
table could switch to read-only schema inspection and back. Closing the table
retained the independent query/result tab; a deliberate Navigation Pane
double-click reopened the table. No write command was invoked, and the source
SHA-256 remained unchanged. The private fixture and native captures are not
published or redistributed by this record.

This was macOS at 2×, 1280×820 logical content plus native title bar. The reader
reported the Ace2019 file profile; the title's Access 2016 compatibility-family
label does not identify its producing application. Initial observations stayed
at Working until a later pointer event, after which the completed view appeared.
A separate public-runtime Worker Open/Page probe against the same fixture
completed in milliseconds and delivered its callbacks. The delay remains a
native repaint/frame-delivery or stale-observation question; it is not evidence
of an engine hang or successful cancellation. No polling workaround was added.

The broader browser gate is still incomplete: larger MDB/ACCDB fixtures, paging,
NULL/error/resource/cancellation races, filter/sort/totals, full keyboard and
assistive-tool traversal and other platforms require their own observations.
This single-row journey does not establish native Access equivalence or writes.

The parallel UI pass fixed an accidental-open defect: adjacent-row edge clicks
could form a global double-click even with one click per object. The regression
failed before the fix and all three focused navigation checks passed afterward.
Same-object pointer pairing now has one shared workspace owner used directly by
navigation and designer controls. Join labels now qualify both endpoints and
provide localized accessible kind/removal names in all eight catalogs.

All 23 focused Query Design checks and four catalog checks passed, alongside
strict all-target UI/desktop Clippy, formatting, dependency boundaries and local
documentation links. The full UI suite was not repeated. Four offscreen wide
designer frames were reviewed: English light/dark at 1280×820, 1×, and compact
German light/dark at 900×580, 1.25×. Compact source controls retain their existing
scrollports. Explicit join controls remain a visual/workflow adaptation of the
reopened published join-line reference.

## Native graphical review resumed — 6 November 2026

The user resumed native app-window checks. A fresh macOS desktop build was opened
with the resource-free `query-design-wide` synthetic scene. The observed window
was 2560×1696 pixels at 2×: 1280×820 logical content plus the native title bar.
System theme initially selected dark. Home/Query Design proportions, the source
cards, ruled grid, object tabs and File/Open/Options were reviewed; switching the
synthetic host to light preserved the layout without overlapping controls.

The native Font dropdown starts with the search input. Pasting `selawik` into
that input reduced the installed-family catalog to Selawik. Formatting remains
unavailable. This review used invented data and did not open or modify a database.

The review tool exposed the Backstage controls but did not reliably expose the
workspace accessibility tree or deliver direct typing/function keys. Native F6,
Escape and full assistive-tool traversal are therefore unverified; headless key
tests do not substitute for those observations. Later actions also encountered
the tool's user-state-change guard, so no further native interaction was forced.
Windows/Linux behavior, monitor transitions and native Access comparison remain
unqualified. Earlier dated suspension records below retain their historical scope.

The source-field Join to menu now shares the existing guarded keyboard context
menu implementation with Field editors. Keyboard submenu activation transfers
focus to its first live item; the pointer workflow is unchanged. The focused
Query Design gate passed all 22 cases, including explicit keyboard join creation,
Escape owner return and existing Field-menu checks. Strict all-target UI/desktop
Clippy, formatting, dependency boundaries and documentation links passed. These
headless results do not establish the native keystrokes that the review tool
could not verify. The full UI suite was not repeated for this local menu change.

## Query Design keyboard panes and menus — 5 November 2026

The shared designer exposes separate source-list and grid focus panes. F6 and
Shift+F6 use current enabled controls, with object/view scope checks on deferred
entry. Each source card has one Tab stop; arrows/Home/End reveal its selected
field. Space/+/− change typed projection visibility or use existing bounded
append admission. Ordered keys retain their event positions, repeated output keys
do not repeat mutations, and imported name casing, aliases, criteria and duplicate
projections remain intact. Field Shift+F10 opens the existing alias/remove menu;
Escape returns to that editor. Focused text inputs have an explicit theme-accent
outline that remains visible when the caret blinks off.

The full UI gate passed all 269 cases. All 21 Query Design cases passed again in
a focused follow-up covering the final focus-outline paint refinement. Earlier
source tests exposed an arrow-focus reset; it was fixed before the full gate.
The initial repeat fixture was corrected
to establish a genuinely held key, since egui normalizes repeat from its key state.
Strict UI all-target Clippy, formatting, dependency boundaries and documentation
links passed. Desktop tests were not repeated; no public action or host contract
changed and no backend functionality was introduced.

Four normal-host offscreen frames were reviewed on macOS with Windows OS
simulation at 1280×820 logical pixels, 1×: upper-source and lower-grid F6 focus in
light/dark. The actual published criteria capture was reopened. Its selected
cell outline guides the focus refinement; the [Microsoft keyboard contract](https://support.microsoft.com/en-us/accessibility/access/keyboard-shortcuts-for-access)
provides the query-pane and context-menu commands. The broader workspace cycle,
bounded-list Home/End behavior and dark styling remain adaptations. Native
multiselection, complete cell navigation and Windows/Access interaction parity
are unqualified. No native windows were opened.

## Field labels and unused datasheet space — 5 November 2026

Query Design displays bound local Field names separately from their Table row,
matching the reopened published criteria capture. Focus, unchanged replacement,
wildcards and incremental known-name editing preserve the exact typed source.
Other text remains ordinary checked expression input; the editor does not guess
a source after an ambiguous correction. This does not qualify native field-editor
interaction parity.

Datasheets continue subtle grid rules below real records and the insertion row,
following measured columns, row pitch, zoom and scroll geometry. The reopened
private Home capture supplies the light-layout reference. Background rules create
no rows, selection targets or clipboard cells; empty messages and totals remain
above them. Collection layouts are unchanged.

The full UI batch passed 262 of 263 cases. The sole failure was a new SQL-string
assertion that omitted the builder's expression parentheses; after correcting it,
all three new Field-editor tests passed. Both new filler tests passed in the full
batch, covering 150% zoom, offset 100, empty/insertion/totals, blank pointer clicks,
clipping and scrolled row phase. Strict all-target UI/desktop Clippy, formatting,
dependency boundaries and 7,791 documentation targets passed. Desktop tests were
not repeated for this shared-presentation change.

Six normal-host offscreen frames were reviewed at 1280×820 logical pixels, 1×:
datasheet, empty and wide Query Design in light/dark. Twelve compact German and
Japanese frames cover Options, File/Open and wide Query Design in both themes at
900×580 logical pixels, 1.25× (1125×725 PNGs). Controls do not overlap; compact
Query Design uses its existing scrollports for later groups, columns and criteria.
Rendering ran on macOS with Windows OS simulation and no native windows. Dark
styling, complete modern Query Design Ribbon geometry and native interaction
remain unqualified by retained Access captures.

## Normal startup, Query Design and paging polish — 5 November 2026

Normal startup now includes the unavailable template search and Blank Database
tile. File shows New, Info, Save, Save As, Print, Close and Account in the normal
host as well as the synthetic preview. Unsupported commands remain disabled;
New only displays an unavailable creation page. No recent files, account identity
or cloud connections are invented. All eight Backstage catalogs use neutral
unavailable wording.

Query Design uses Ribbon View/Run/Add Tables instead of a duplicate body toolbar.
Home's View menu also handles the scratch SQL object. Switching to cached results
does not execute a query. Bounded source cards scroll their own field lists on
the gray canvas. Datasheets retain measured column widths and horizontal position
across page changes, scoped to the object/source/ordered schema; row selection
identities remain page-local.

The selected batch passed all 64 desktop tests and 257 of 258 UI tests. The sole
failure was an old assertion that SQL's Home View menu was disabled; its updated
test passed separately, preserving the table-navigation and schema-action checks.
Strict UI/desktop all-target Clippy, formatting, dependency boundaries and 7,790
documentation targets passed. The geometry test uses actual pointer resize and
horizontal scrolling through page offsets 0 → 100 → 0, checking separate object,
table, source and schema identities. Query tests check one Run control in each
SQL layout and the existing checked service actions.

Eight normal-host frames were rendered offscreen on macOS at 1280×820 logical
pixels, 1×: startup, File/Open, Query Design and wide Query Design in light/dark.
Startup, File/Open and wide Query Design frames were reviewed against the actual
cached startup/Open and published criteria references. Dark styling and the full
modern Query Design Ribbon have no matching retained Access capture. Qualified
Field labels and the explicit join controls remain approximations. No native
window was opened and no Windows/Access interaction comparison was performed.

The synthetic preview supports screenshot-guided visual and interaction review
independently of database behavior. It reuses the shared workspace
renderer and existing view/action model. Its separate desktop host never creates
a database worker, file dialog or save worker. Synthetic responses cannot open,
query or modify a real file. Unavailable Ribbon commands remain disabled in both normal and synthetic hosts.

```sh
cargo run -p tablecraft-desktop -- --mock
cargo run -p tablecraft-desktop -- --mock --mock-view design
cargo run -p tablecraft-desktop -- --mock --mock-language ja --mock-dark
```

Other scenes cover Options, ad-hoc SQL, saved queries, attachments, multivalues, stored
history, edit drafts, reviewed edits, recovery, File/Open, About, empty tables,
loading and read errors. They review existing
presentation states; simulated validation/save outcomes are not engine evidence.
The normal optional database path conflicts with mock mode.

Saved-query Run now collects declared parameters in staged dialogs, one value at
a time. The `saved-parameters` scene starts at the first prompt for visual review;
normal inspection stays inert. Earlier inline-parameter-pane records below refer
to the preceding presentation. The current original icon inventory is 134 designs
with 536 themed/disabled SVGs, including the attachment paperclip.

File → Options selects System, Light or Dark and the interface language. These choices
apply to the current session. Selawik remains the primary font; bundled regional
Noto Sans CJK fallbacks supply Japanese, Korean and Simplified Chinese glyphs.
Font sources, hashes and OFL notices live in `assets/fonts/`.

Fluent (`fluent-bundle`, from fluent-rs) handles bundled resources. Each locale
has 23 section files: `shell`, `ribbon`, `backstage`, `creation`, `table-draft`, `datasheet`, `query`,
`saved-query`, `design`, `editing`, `insertion`, `deletion`, `collections`,
`navigation`, `objects`, `diagnostics`, `recovery`, `settings`, `find`, `filtering`, `zoom`, `totals` and `query-design`
`.ftl` files under `locales/`. Languages are English, Spanish, German, Russian, Japanese
(`ja`; `jp` is accepted as an input alias), Korean, Simplified Chinese (`zh-CN`)
and Brazilian Portuguese (`pt-BR`). Catalog tests check syntax, exact message and
variable parity, formatting and fallback diagnostics. Translations are initial
engineering translations pending native-speaker review.

User/database names, SQL, stored expression text, cell contents and raw service
error details remain literal. UI language does not select database comparison,
wildcard, time-zone or regional value-format policies. Missing/invalid messages
have a diagnosed English fallback; counters retain no message arguments.

The Ribbon uses original generated SVG command icons from
`assets/icons/tablecraft/`, with light/dark and neutral disabled variants.
Their generator and hash manifest retain reproducible source geometry; the
artwork uses the repository license. Earlier dated verification records below
refer to the prior Microsoft Fluent subset, which remains inert source material.

The actual retained [Access captures](VISUAL_REFERENCES.md) govern light
Ribbon/datasheet/Table Design/Backstage proportions. Published Microsoft parameter
and attachment dialog images extend the [reference record](VISUAL_REFERENCES.md#published-dialog-references--5-november-2026).
Dark mode and other uncaptured dialogs remain visual adaptations. Reference
inspection alone does not establish native interaction parity. Offscreen render evidence is separate
from native platform interaction and Windows Access behavior.

## Render review

```sh
TABLECRAFT_PREVIEW_DIR=.cache/ui-previews \
TABLECRAFT_PREVIEW_LOCALE=ja \
TABLECRAFT_PREVIEW_REGIONAL_LOCALE=ja-JP \
TABLECRAFT_PREVIEW_THEME=dark \
TABLECRAFT_PREVIEW_SCENE=options \
cargo run -p tablecraft-ui --example render_preview
```

Omit `TABLECRAFT_PREVIEW_SCENE` to export all 89 scenes. Artifacts are PNGs at
1280 × 820 logical pixels, default 1× scale, using Windows keyboard conventions on the
local renderer. Animated pending and focused-text scenes advance exactly three frames rather than waiting
for their spinners to become idle. The development-only renderer requires a GPU adapter; it does not
open an OS window. Keep generated images in ignored local output directories.

For the source-free 255-field draft, select `initial-table-draft` with
`TABLECRAFT_PREVIEW_INITIAL_EDIT=wide-first` or `wide-last`. These modes use the
shared draft commands, move focus away from Click to Add and send horizontal
wheel input to show the first or last field with the active field-count feedback.
They assert that the requested field header is inside the rendered viewport.
Use both themes for the ordinary 1280×820, 1× review; these modes neither open a
database nor qualify native creation or insertion. No retained Access capture
shows this exact maximum-count status surface.

Set `TABLECRAFT_PREVIEW_WIDTH` and `TABLECRAFT_PREVIEW_HEIGHT` to review another
viewport, for example the desktop minimum of 900 × 580. Use a different output
directory to keep those artifacts separate from the default-size review.

Set `TABLECRAFT_PREVIEW_SCALE` to a finite value from 1 to 2 to review display
scaling (for example `1.25`, `1.5` or `2`). Width and height remain logical
points; a 900 × 580 frame at 2× exports 1800 × 1160 physical pixels. Scaled
filenames include an `@2x` or corresponding fractional-scale suffix so they do
not overwrite the default 1× frames. Use distinct directories for different
logical viewport sizes. Offscreen DPI simulation does not verify native monitor
switching, operating-system scaling or a platform's window chrome.

## Local verification — 4 November 2026

The coordinated presentation/host batch passes 70 shared UI tests and 23 desktop
tests, including actual theme/language selection and localized mock startup.
All eight locales × both themes × twelve scenes draw successfully with zero
localization diagnostics. Complete catalog message/variable parity, exceptional
fallback behavior, literal argument preservation and CJK glyph coverage pass.
Strict Clippy, formatting, documentation links and dependency-boundary checks pass;
the engineering scripts' 60 tests also pass. No full engine-suite rerun was needed
for this presentation-only change.

The local macOS offscreen renderer exported 192 default-size PNGs at 1280 × 820,
1× scale with Windows keyboard conventions. Representative light/dark, CJK,
long German/Russian labels, collection and edit/review surfaces were opened and
inspected. Five additional Russian scenes were exported at the desktop minimum
900 × 580; compact datasheet, history and review renders were inspected. The
review corrected field-grid width/gutters, long Ribbon wrapping, input boundaries
and collection-column widths. Overflowing Ribbon and record controls remain
horizontally scrollable rather than clipping inaccessible commands.

These are local mock/render observations, not Windows execution, screen-reader
qualification or native Access behavioral comparisons. Translations and surfaces
without retained Access captures still require the separate reviews noted above.

## Follow-on navigation and state review — 4 November 2026

That review covered sixteen scenes. Empty tables retain their
actual declared headers alongside the empty notice, with no invented new-record
row. Loading and read-error scenes preserve the last synthetic snapshot;
cancellation is local to the mock host. The default mock Table Design command
now uses the same existing ViewSchema intent as the native host and prepares its
synthetic declaration locally instead of requiring a preloaded schema.

Object navigation uses full-row hit regions and stable document/object widget
IDs, including distinct identities for a table and saved query with the same
name. Filtering earlier rows preserves focus; replacing the document discards
it. Its eight navigation messages now have their own `navigation.ftl` in every
language. Backstage has left-aligned Back/Open/About/Options SVG controls and
independent section scroll state.

The lower General property sheet is compact, full-width, left-aligned and
read-only. Its overflow scrollbar appears only when needed; actual scroll tests
reach Validation Text and the collapsed Native details. Plain Up/Down moves only
the focused current field and reveals it once, including across virtual rows.
Modified keys, property-text selection, replaced metadata and modal overlays
remain isolated. Ribbon commands similarly reveal only on gained focus; manual
scrolling is preserved. Disabled mock and background field controls expose no
Click/Focus actions and reject forced assistive activation.

The coordinated batch passes 78 shared UI tests and 23 desktop tests, including
all 256 language/theme/scene drawing combinations with zero localization
errors. The updated renderer exported all 256 default-size PNGs; representative
empty, loading, error, About, navigation and Design renders were opened for review. Strict Clippy, formatting, documentation links and dependency guards
pass. The 35 curated Fluent SVGs and retained MIT notice match their recorded
hashes; normalization preserves upstream geometry. These observations retain the
same local-render/native-platform limits as the preceding review.

## Query, collection and save lifecycle review — 5 November 2026

The preview now has 39 scenes. The additional cases use existing shared UI
transitions and synthetic responses; they add no database or task service.
Choose one with `--mock-view NAME` or `TABLECRAFT_PREVIEW_SCENE=NAME`:

| Area | Additional scene names |
| --- | --- |
| Queries | `query-running`, `query-error`, `saved-inspecting`, `saved-running`, `saved-error`, `saved-parameters` |
| Collections | `collection-loading`, `collection-error`, `collection-unassigned`, `collection-empty`, `collection-null`, `attachment-null`, `history-null` |
| Editing and saves | `edit-checking`, `edit-validating`, `edit-rejected`, `save-applying`, `save-cancelling`, `save-resolving`, `save-saved`, `save-cancelled`, `save-failed`, `recovery-diagnosis` |

Saved-query rerun/error scenes retain their previous complete sample result.
The parameter pane has an explicit overflow scrollbar; wheel tests reach its
last date input, NULL control and hint without changing bindings. Collection
scenes distinguish unassigned, assigned-empty and actual NULL members. Empty
collections retain declared headers. Initial metadata column sizing samples a
bounded display prefix while preserving complete values and user resizing.
Collection resizing is scoped to the document, parent table and field; other
parent rows of that field retain their widths without affecting unrelated fields.

Terminal save headings distinguish completed, cancelled and needs-attention
outcomes. The last heading does not imply rollback: the literal host message can
retain an established save outcome or unresolved resource-release facts.
Applying/cancelling/resolving scenes exercise existing presentation states only;
no real save, receipt or journal is created by the mock host.

The coordinated batch passes 86 shared UI tests and 23 desktop tests, strict
Clippy and formatting. All 624 scene/language/theme drawing combinations pass
with zero localization diagnostics. Local default-size macOS GPU renders were
reviewed for parameter scrolling, attachment MIME widths, empty headers and
terminal outcome presentation. These observations do not qualify native window
behavior, accessibility tools or Access compatibility. Query parameter,
collection, edit/save and dark surfaces still lack retained Access captures.

## Datasheet and View control refinement — 5 November 2026

Comparison with the actual retained Home/datasheet and Table Design captures
identified excess View-group width, left-aligned numeric values and a broad gap
above the grid. The existing two view actions now share a localized large View
dropdown. Its icon changes with the current table view; it preserves busy/query
and modal restrictions. Keyboard and assistive activation use the same existing
actions. The compact document strip joins directly to the grid.

Cells carry an explicit horizontal-alignment hint through the presentation DTO.
The runtime derives default right alignment from actual numeric/date carriers,
and desktop only maps the hint. Plain text, including numeric-looking text,
remains left-aligned; the renderer does not parse formatted strings. This adds no
reader or query capability and does not implement native TextAlign overrides.

The batch passes 87 UI tests, 23 desktop tests and three focused runtime display
tests, with strict Clippy across all three packages. All 624 scene/locale/theme
drawing combinations remain passing. The updated renderer exported 39 light
English frames; datasheet and Design were compared with the private captures.
A Russian dark datasheet was also reviewed at 900 × 580, 1× scale. View-menu tests
exercise Enter, Escape, assistive activation and existing source/busy guards.
These remain local renderer/test observations, not Windows Access comparisons.

## Long names and compact dialogs — 5 November 2026

`--mock-view long-names` supplies a synthetic 64-character table name and a long
workspace filename. Document tabs use bounded one-line captions, retain complete
literal names for hover/accessibility and keep source identity independent of
translated labels. Horizontal overflow remains scrollable; gaining focus reveals
a tab once without overriding later manual scrolling. Disabled background tabs
expose no activation/focus actions.

The title bar reserves space for its current status and truncates only the visible
workspace title. Edit and collection dialog bodies scroll within the viewport;
critical close, review, apply and recovery actions retain their existing rules
outside the variable-height content. Full literal diagnoses and edit values remain
available rather than being shortened to fit. These dialogs still have no retained
Access visual capture; their layouts remain provisional.

The batch passes 94 UI tests and 23 desktop tests, strict Clippy, formatting,
documentation links and dependency guards. All 640 scene/locale/theme drawing
combinations pass with zero localization diagnostics. Compact regressions use
actual wheel events to reveal the final diagnosis line while retaining visible
actions. One tab test initially exceeded the harness settling limit because its
hover tooltip was animating; it now moves the pointer away after scrolling before
waiting for idle, retaining every behavioral assertion.

Six local GPU frames were exported at 900 × 580, 1× scale: English light long
names, datasheet, review and attachments; Russian dark long names and recovery.
The long-name/title, ordinary title, review and recovery layouts were opened for
visual inspection. These remain macOS offscreen observations; no native Windows
or assistive-tool qualification follows from them.

## Display scaling and query keyboard review — 5 November 2026

The renderer now accepts explicit 1×–2× scale while keeping logical viewport
sizes fixed. The existing Ribbon overflow/focus test runs at 1×, 1.25×, 1.5× and
2×, retaining physical-pixel edge checks, exact glyph clipping and manual scroll
assertions. Four scaled frames were exported and their physical dimensions checked:
English light datasheet at 1350 × 870, Russian dark long names at 1125 × 725,
Japanese light Design at 2560 × 1640 and Chinese dark parameters at 1800 × 1160.
Cyrillic/CJK and existing selection/focus presentation were reviewed. The Japanese
navigation heading exposed an orphaned final character; it now truncates on one
line with its full name retained for hover/accessibility, following the Access
capture. No speculative pixel-snapping changes were needed.

Long multiline SQL is now bounded by a scrollable editor so Run remains visible.
Full SQL and the existing run shortcut remain unchanged. Actual Tab traversal of
12 saved-query prompts reproduced a focused NULL control outside the viewport;
parameter controls now reveal themselves on gained focus only. Modal Tab/ShiftTab
and Escape probes found no additional defect and retained save-owner restrictions.
Existing SQL-editor Tab indentation is unchanged. That review did not yet implement workspace pane cycling; [Microsoft's keyboard reference](https://support.microsoft.com/en-us/accessibility/access/keyboard-shortcuts-for-access)
documents F6/Shift+F6 navigation and supplies the contract for the following slice.

The batch passes 96 UI tests and 23 desktop tests, strict Clippy, formatting,
documentation links and dependency guards. The complete 640 locale/theme/scene
draw checks remain passing; the four Ribbon scales are a separate focused
geometry check. Invalid zero, oversized, NaN and infinite renderer scales refuse
before output-directory creation. Offscreen review still does not qualify native
monitor transitions, Windows interaction or screen-reader tools.

## Workspace pane navigation — 5 November 2026

F6 moves to the next available pane and Shift+F6 moves backward. The current
cycle includes Document, query Results, Design Properties, Navigation and Ribbon,
skipping absent panes. It uses the existing table/query/editor and metadata
surfaces. Focusing a pane issues no database read, query or editing action.
Ctrl+F6 and other modified variants remain available for their separate contracts.
Backstage, popup menus, disabled hosts and collection/edit modals suppress this
workspace cycle, preserving their existing keyboard and save-owner behavior.

The registry uses enabled focusable responses from the current draw. Returning
to a virtualized table/result selection reveals its original cell or record
without changing selection mode. Design entry retains a logical source/field
witness until the selected field renders, with an eight-frame retry ceiling. New publications invalidate pending
entry even when names, source revisions and page offsets match. Read-only
property values retain literal text selection and show a focus outline.
These local semantics follow the documented shortcut direction; exact Windows
traversal order remains unverified.

For visual review, `TABLECRAFT_PREVIEW_F6_STEPS=1` through `5` sends that many
actual F6 key presses after preparing the chosen mock scene. Initial scene focus
determines the starting position. Output names include `-f6-N` before any scale
suffix, preserving the unmodified scene frames. The renderer still constructs
only the resource-free mock host.

The coordinated batch passes 102 UI tests and 23 desktop tests, including actual
virtualized Table/Results selections in cell and record modes and compact Design
entry. Strict Clippy, formatting, documentation links and dependency guards pass.
All 640 locale/theme/scene draw checks remain passing. Follow-up scoped pane and
Ribbon checks passed after bounding the Design retry and adding the visible
Ribbon-tab focus outline found during review.

Six local mock frames were exported with actual F6 input: four English light
Design steps at 900 × 580, Russian dark Design at 1.25× and Japanese light Query
at 2×. Field/property and Ribbon focus outlines were inspected; the Ribbon frame
was exported again after its outline correction. An oversized renderer F6 sequence
refuses before output-directory creation. These are offscreen UI observations,
not native Windows keyboard or screen-reader qualification.

## Long service reports and failure recovery — 5 November 2026

The additional `long-read-error`, `long-query-error` and `long-saved-error` scenes
retain previous complete table/query snapshots and exact saved-query input
choices. Their multiline English reports are literal synthetic host payloads;
interface labels still use the selected Fluent language.

Workspace and saved-query failures share a bounded, full-width scroll region.
Copy details copies the complete literal report, including line breaks, quotes
and control characters, independently of the selected cell. Its interface copy
has a separate `diagnostics.ftl` section in every locale. The report remains
selectable; a failure never retries an operation or clears a complete result.
At compact sizes, SQL/parameter viewport heights reserve space for existing
Run/Inspect controls and a visible previous result.

A reproduced deferred-focus race also now preserves newer Navigation focus:
queued pane entry compares its focus witness before applying, and discards an
entry superseded by a newer focus choice. The witness is comparison-only and is
never requested as a future focus target. Failures do not introduce automatic
focus moves, reruns or result publication.

The batch passes 107 shared UI tests and 23 desktop tests, strict Clippy,
formatting, documentation links and dependency guards. All 688 scene/locale/theme
drawing combinations pass with zero localization diagnostics. Tests cover full
literal copying, actual wheel access to the report's final line, simultaneous
long SQL/report layout and 12 saved prompts with a retained visible result.
The newer-focus race first failed against the prior behavior and passes after
the comparison guard; existing virtualized pane-entry cases remain passing.

Five compact local GPU frames were exported: English light read/query/saved
failures, Russian dark saved failure at 1.25× and Japanese light query failure at
2×. Representative query/saved and Russian layouts were opened for review.
Inline failure placement remains provisional because no retained Access capture
establishes this surface. No native window, Access or screen-reader qualification
follows from these offscreen observations.

## Replacement reports and delayed pane focus — 5 November 2026

A replacement literal service report now starts at its beginning, even when its
length and geometry match the previous report. An unchanged report retains its
scroll position through theme and language changes. The existing scroll/copy
scenario exercises both transitions and copies the complete replacement text.
The replacement assertion failed against the previous scroll identity before the
fix; reports remain scoped to their owning source.

Pane entry also yields to a newer focus choice after the queued request has been
consumed but before its virtualized cell, record or Design field appears. The
comparison-only witness never becomes a restored focus target. Existing logical
selection and cell/record mode remain unchanged.

The coordinated batch passes 108 UI tests and 23 desktop tests, including all
688 scene/locale/theme drawing combinations. Formatting, strict selected-package
Clippy and the native desktop build pass. These are presentation checks, with no
new database functionality or native Access compatibility claim.

A subsequent focused Options round-trip check passes through the actual shared
File, Options, Dark, Japanese and Back controls. It retains typed saved-query
inputs, their exact retry target, both original complete result allocations and
an independent ad-hoc SQL draft. Returning to the workspace exposes the enabled
translated saved-query Run control without localization diagnostics. This is a
headless interaction check; it does not close the native locale-selection limit
recorded in the [desktop observation](DESKTOP.md#native-mock-observation--5-november-2026).

## Headless readability and localized navigation — 5 November 2026

Selected editable text now uses the normal text ink over its blue selection
background in both themes. egui uses its selection stroke color for selected
glyphs; the red accent remains on TableCraft's explicit focus outlines. A system
badge on a selected, focused navigation row likewise uses normal ink; ordinary
badges retain their muted color. The palette audit measured the former selected
text pairs at approximately 3.96:1 (light) and 4.37:1 (dark), versus 9.73:1 and
8.66:1 with normal ink. This addresses those specific pairs, not general
accessibility conformance.

A compact Russian dark saved-query scenario exercises F6 through prompts,
results, Navigation and Ribbon, plus reverse entry, at 1.25x and 1.5x. The harness
sets scale during construction and asserts an actual 900 by 580 logical viewport;
changing zoom after construction would test a smaller effective viewport.
Traversal retains the exact typed retry inputs, selected result cell, complete
result allocation and separate SQL draft, without database actions.

The coordinated headless batch passes 112 shared UI tests and 23 desktop tests,
including the existing 688 locale/theme/scene drawing combinations. Formatting,
strict selected-package Clippy, documentation links and dependency guards pass.
Focused paint checks inspect actual selected glyphs, selection fills and focus
rings in both themes, plus badge colors across focus/selection transitions.
No native application was activated or manipulated for this batch.

## Mock workflow consistency — 5 November 2026

Successful synthetic table, Design and supported SQL responses clear a prior
workspace failure report. An unsupported SQL draft still produces its explicit
mock refusal. Releasing retained synthetic save resources now yields the existing
terminal needs-attention presentation rather than claiming a completed save;
recovery remains a separate action. Neither path writes a database.

Backstage Open failures reuse the shared bounded literal report display, including
Copy details and replacement-report scroll behavior. The compact-layout check
retains the exact path/password and keeps Open/Back reachable; copying reports
never dispatches a database action. The retained Backstage capture shows Account,
so Open diagnostic placement remains an adaptation.

The normal desktop picker title/filter and host-generated cancellation/stale-view
notices now use the selected Fluent locale. Backend error payloads and database
content remain literal. Native dialog display is deliberately untested while
non-headless verification is suspended.

Closing and reopening a synthetic collection now retains its original assignment,
member count and literal NULL/duplicate payloads. Loading/error scenes retain
their explicit lifecycle state. Scene-specific children apply only to their
matching parent identity and membership; opening a different row uses that row's
ordinary fixture. Parent summaries and selection are retained.

The coordinated batch passes 117 UI tests and 23 desktop tests, including all
688 scene/locale/theme drawing combinations, strict selected-package Clippy,
formatting, documentation links and dependency boundaries. No native window or
file dialog was opened for this work, and no new database capability was added.

## Complete mock retry admission and Open render — 5 November 2026

Admitted saved-query inspection/execution and record navigation clear a previous
global cancellation report, matching the other synthetic read routes. Stale
source targets preserve the report and do not initiate a retry. Record navigation
now publishes from the exact requested ordinal rather than a rounded page
boundary. A request for record 8 first reproduced the old offset-0 failure, then
returned offset 7 with CustomerID 1008 after the correction.

The resource-free `long-open-error` scene adds a populated synthetic path, masked
synthetic password and long literal failure report to Backstage Open. The current
inventory is 44 scenes. Two current-source PNGs were exported and opened: German
light long names and Russian dark Open failure, both at 900 by 580 logical points
and 1.25x (1125 by 725 physical pixels). The Open frame keeps Copy details, path,
masked password, Open and Back visible; the diagnostic body scrolls separately.
The long-name frame retains distinct title/status areas, truncated object names
and scrollable Ribbon/record commands. These are offscreen macOS observations,
not native window, Windows or assistive-technology qualification.

The sandbox initially had no GPU adapter; the same offscreen renderer succeeded
with GPU access outside that restriction. It created no application window and
used no native UI automation. The user's suspension of non-headless checks
remains in effect.

The final coordinated batch passes 118 UI tests and 23 desktop tests, with all
704 scene/locale/theme drawing combinations and zero localization diagnostics.
Strict selected-package Clippy, formatting, documentation links and dependency
boundaries pass. No new backend functionality or native interaction qualification
is implied.

## Mock action admission and localized save reports — 5 November 2026

The synthetic host checks save ownership independently of the visible disabled
controls. Stale close/acknowledge actions must match the current request or save
identity; recovery/release additionally require their retained capability flag.
A cancellation request leaves the matching save pending and cannot overwrite an
already finished outcome or imply rollback. Terminal cancelled outcomes remain
separate explicit fixtures. Unrelated open/read actions cannot replace a save
owner before acknowledgement.

Host-authored save reports use the shared `editing.ftl` section in each locale.
Current-operation status stays distinct from the last completed receipt, including
matched/changed counts and recovery/release restrictions. This formats typed host
outcomes; it does not translate arbitrary backend errors or database content.
The [acceptance boundaries](DESKTOP.md#current-acceptance-boundaries) distinguish
source/headless evidence from the remaining native/reference/language review.

Verification covers all 122 UI tests and 23 desktop tests: 121 UI tests and the
desktop suite passed in the final coordinated run; the expensive scene-matrix
function passed separately and was deliberately skipped in that repeat. Its
704 scene/locale/theme combinations remain passing. Existing desktop receipt
checks now compare complete English and German reports, exact counts and retained
flags, with zero localization diagnostics. Formatting, strict selected-package
Clippy, local documentation links and dependency boundaries pass. Verification
remained headless throughout.

## Ribbon, title and original icon review — 5 November 2026

The title strip now uses a small original app glyph and compact mock-only disabled
Save/Undo/Redo quick access, followed by the literal document title and existing
status. Gray Ribbon tabs are separate from the inset rounded command tray;
contextual tabs retain their red styling. Object tabs now use neutral borders
and small object glyphs. The retained Access Home/Design captures were opened
while implementing these surfaces; PaintCraft's legacy Ribbon was consulted for
compact layout mechanics, without copying its artwork.

The active icon set has 49 original command compositions and 196 light/dark and
neutral disabled SVG variants. Selection, Advanced, Toggle Filter, Validation,
Lookups, Macros and Dependencies have distinct artwork. Builder and Insert/Delete
Rows are inert mock previews in the captured Design arrangement. The owning
generator reproduces all files and their SHA-256 inventory exactly; the older
Fluent subset remains inert source material with its original notice. About now
credits the original artwork and its repository license in every locale.

Seven final PNGs were opened: light/dark icon sheets at 16/32 pixels and five
assembled workspace frames. English light Home/Design and dark Home use
1280 by 820 logical points at 1x. German light Design uses 900 by 580 at 1.25x;
Japanese dark Home uses 900 by 580 at 2x. Initial assembled frames exposed
run-together Ribbon labels: frameless buttons had suppressed their inner margins.
Explicit measured tab widths now preserve side padding, and a painted-glyph gap
assertion covers File/Home/Create/External Data. The frames were regenerated and
reviewed after that correction; the earlier local frames remain separate.

The taller chrome also reproduced a compact long-SQL/result clipping regression.
The existing calculated editor height was being overridden by egui's implicit
64-point scroll minimum. Applying the existing 24-point editor minimum restores
the intended allocation; the unchanged Run/result visibility regression passes.

The final batch passes 124 UI tests and 23 desktop tests, all 704 scene/locale/theme
draw combinations, and actual decoding of every icon variant at command sizes.
Strict selected-package Clippy, formatting, documentation links and dependency
boundaries pass. No native application window was opened or manipulated. These
are offscreen macOS observations; native Windows fidelity remains unqualified.


## Published parameter and attachment dialog alignment — 5 November 2026

The additional Microsoft reference images were opened and their source URLs and
hashes recorded in the [visual reference record](VISUAL_REFERENCES.md#published-dialog-references--5-november-2026).
Shared saved-query Run now starts a source-bound staged session. Each OK advances
one declaration; only the final confirmation commits changed inputs and emits
the existing typed run action. Parameterless runs remain direct. Cancel/Escape
preserve original inputs, complete results and selections. Publication, target,
declaration and original-input witnesses refuse stale acquisition.

Literal prompt labels, one input and a right-aligned OK/Cancel footer follow the
published layout. Explicit VALUE type and NULL controls retain the current typed
profile. Numeric/date content validation still happens at query run; no prompt-time
validator, implicit unresolved-name parameter behavior or Help action is added.
An over-limit draft retains the existing input-limit explanation and reachable
Cancel. Enter belongs to the actual focused widget: value submission advances,
Cancel dismisses, and the type chooser owns its popup keys. Background F6 and
query shortcuts stay gated while acquiring input; backdrop clicks keep it open.

The attachment metadata viewer now has a localized heading and original paperclip.
Its existing filename-first metadata, NULL/assignment distinctions and Close action
are unchanged. Loading-to-Ready checks reproduced a shifted Close identity and a
stale short body clip. An explicit request-bound Close scope preserves focus, and
bounded body remeasurement keeps declared headers and rows visible. Attachment
opening, exporting and mutation remain outside this metadata-only view.

Six final offscreen PNGs were opened: English light unprompted saved query,
parameter acquisition and attachments at 1280 by 820 / 1x; German dark prompts at
900 by 580 / 1.25x; Japanese light prompts at 900 by 580 / 2x; Russian dark
attachments at 900 by 580 / 1.5x. Initial prompt frames exposed ineffective footer
alignment. Measured localized button widths and a flexible spacer now align the
painted footer with the input while retaining OK-to-Cancel keyboard order. The
three prompt frames were regenerated after that fix; initial local frames remain
separate. Literal synthetic parameter names and file metadata stay untranslated.

The final batch passes 127 UI tests and 23 desktop tests, with all 704 scene /
locale / theme combinations and the 50-design icon decode inventory. Formatting,
strict selected-package Clippy, documentation links and dependency boundaries
pass. All source changes remain in presentation; host service contracts and
backend operation scope are unchanged. No native window or UI automation was used.


Regional formatting in exported previews is selected independently with
`TABLECRAFT_PREVIEW_REGIONAL_LOCALE` (default `en-US`). It is not inferred from the
Fluent translation locale. The exporter uses a full-viewport root UI instead of
the test harness's artificial eight-point demonstration frame. Record logical
size, pixel scale, build platform and chosen regional locale with reviewed images.

## Explicit new-row presentation

The `new-record` and `insert-review` scenes retain ordinary editable fields. The
`new-record-generated` scene adds an explicit synthetic AutoNumber metadata flag
for its first field, rendered as read-only `(New)` with no NULL/Value controls.
That placeholder does not reserve or predict an ID. Both remaining fields retain
Omitted/NULL/Value choices. The scene still performs no native I/O; the synthetic
host retains its existing mock notice. Normal-host rendering uses the actual
application chrome without that notice. Native metadata, not a column's name,
selects the generated presentation in actual hosts.

These scenes show the same bounded row-insertion
modal used by the desktop host, with clearly labeled synthetic fields and no
file persistence. Home and the record toolbar expose New row without adding an
invented stored row, generated value or native row ordinal to the datasheet.

Each field distinguishes Omitted, NULL and Value. Changing the choice retains
its text; an accepted review binds the exact current inputs before applying.
Save cancellation, retained resources and acknowledgement use the existing
single save owner. Backend admission remains responsible for supported types,
constraints and native insertion; the dialog does not assume defaults or skip
required programs. This explicit offline dialog is a provisional application
workflow, not a verified replica of Access's inline new-record row.

Normal-host generated-field frames were reviewed offscreen on macOS with Windows
chrome emulation: English light/dark at 1280×820 and 1×, German dark/Japanese light
at 900×580 and 1.25×. The generated placeholder and ordinary field choices remain
distinct, translated help wraps, and the footer stays within the compact viewport.
Artifacts remain local under `.cache/ui-previews/generated-insert-20261107/`.
The retained Table1 screenshot was reopened for its `(New)` row convention; it
contains no corresponding offline insertion dialog. No native windows were opened
and these frames establish no Access inline interaction or save parity.

Five focused insertion UI tests pass. They cover metadata-selected read-only
fields, editable ordinary fields named ID, refusal of substituted generated
values/NULL, retained review/save ownership and the generated scene's sixteen
language/theme combinations without a file host. The connected desktop test
also passes actual creation, table Save and two inserts in each supported initial
schema; native generator IDs are observed only after saving and reopening.


The `delete-checking` and `delete-review` scenes exercise the existing reviewed,
offline single-row deletion UI with synthetic source-bound rows. Home's Delete
placement follows the retained Access Home Ribbon capture. No deletion confirmation
capture is retained: this bounded confirmation layout remains provisional. It
shows the actual reviewed row and count, initially focuses Cancel, and exposes no
implicit acceptance on Enter. Native Access deletion interaction has not been
verified by these headless previews.


The `find` and `find-searching` scenes expose modeless Find controls and a bounded
synthetic pending state. They never search a file or manufacture a match. Native
Find remains host-capability gated; query-result Find and Replace are not
implemented. The public Microsoft Find image in the [reference record](VISUAL_REFERENCES.md)
guides control arrangement; no native interaction or exact scale is inferred.


The `zoom` scene shows the shared resizable read-only viewer over an explicit
synthetic scalar. Sparse virtual rows make long-value review possible without a
full per-frame text layout. The source has an explicit 8 MiB UTF-8 ceiling;
complete Copy retains original line breaks, and eligible native edits delegate
to the existing reviewed workflow. The [public Zoom reference](VISUAL_REFERENCES.md#published-dialog-references--5-november-2026)
was opened headlessly; its blue article annotations are not UI assets. This scene
provides presentation review, not native Access behavior verification.


The `filtered`, `filter-empty`, `filter-disabled` and `filter-error` scenes use
predetermined synthetic memberships over the invented fixture. They show retained
counts, original native ordinals, empty results, temporarily disabled criteria and
failed reads that preserve the previous view. Their explicit synthetic notice is
not a native filtering or mutation result.


The `sorted` scene shows predetermined descending Customer ID membership over the
complete invented fixture. It exercises an editable native-view presentation,
original physical identities, zero filter criteria, the heading sort glyph and
real Remove Sort intent. Its explicit synthetic notice supplies no native
sorting, editing or save/reopen comparison evidence.

The German light and dark `sorted` frames were exported and opened on macOS at
1000 × 680 logical points and 1.25 pixel scale (1250 × 850 pixels), using `de-DE`
regional formatting. The local review files are
`.cache/ui-native-sort-review/de-light-sorted@1.25x.png` and
`.cache/ui-native-sort-review/de-dark-sorted@1.25x.png`. Both show descending
Customer ID values, the header direction glyph, enabled Remove Sort and disabled
filter controls for the zero-criterion view. The unfiltered count and sort status
remain readable in both themes. Rendering used the offscreen GPU exporter; no
native application window or Access comparison was involved.

## Independent object tabs — 5 November 2026

The `objects` scene opens two tables, a saved-query inspection and the scratch SQL
editor, then reactivates Customers without a native worker. Each tab has its own
close control and stable identity; the ordinary datasheet scene starts with just
the actual Customers object and the functional SQL opener. Neither scene creates
a placeholder Query or separate Design object. The current 57 × eight × two
matrix passed (912 combinations), alongside focused lifecycle/layout checks.

German/de-DE objects and datasheet exports were inspected in both themes at
1000 × 680 logical pixels, 1.25 scale (1250 × 850 physical pixels), using the macOS
offscreen GPU renderer. PNGs remain ignored at
`.cache/ui-objects-review/de-{light,dark}-{objects,datasheet}@1.25x.png`.
The retained actual Home capture was reopened. Compact tab placement and close
controls were compared; no exact retained mixed-object or dark-mode Access
capture exists. No native window was opened, and these images do not establish
platform interaction or native database compatibility.

## Unloaded object states — 5 November 2026

The `object-loading` and `object-error` scenes have a real opened synthetic Orders
tab without a row publication. They distinguish that state from loaded-empty
results and retain the complete existing diagnostic renderer. Retry dispatches
only synthetic responses in mock mode; it has no database worker. Loading is
explicitly animated for bounded offscreen frame export. The current matrix is
59 scenes × eight locales × two themes (944 combinations).

German/de-DE light/dark loading/error images were rendered and inspected at
1000 × 680 logical pixels, scale 1.25, using macOS offscreen GPU output. PNGs stay
ignored under `.cache/ui-object-status-review/`. There is no matching retained
Access state capture; the exact presentation is provisional. No native window
was opened. The preview-only animated classification was verified by successful
bounded loading-frame export after the full functional/matrix gate.


## Field filters and datasheet polish — 5 November 2026

The inventory now contains 61 scenes, adding `field-filter` and
`field-filter-error`. The complete 976-combination matrix passed with eight
languages and both themes. All 194 UI checks passed; the final memory-layout and
title-command presence follow-up passed 193 functional checks with only the
already-passed matrix omitted. Synthetic filter Apply deliberately returns a
retained mock error rather than pretending to evaluate native predicates.

Ten German/de-DE PNGs were exported and opened under ignored
`.cache/ui-polish-review/final/`: Datasheet, Options, field-filter, field-filter
error and empty filtered table in both themes. They use 1000 × 680 logical
pixels at 1.25 scale (1250 × 850 physical pixels), macOS offscreen GPU rendering
and Windows keyboard conventions. Native window controls are platform-compiled;
these macOS frames do not qualify Windows/Linux title controls. The unprivileged
renderer had no GPU adapter; the same windowless renderer succeeded with local
GPU access. No application window was opened or activated.

The revised gear/cylinder, compact shell, formatting examples, NULL marker,
centered captions, retained error input and New row/empty-message separation were
visually reviewed. The actual retained Home capture was reopened. There is no
retained Access Options/common-filter/dark-theme capture, so those presentations
remain adaptations rather than verified pixel matches or native interactions.


## Datasheet Totals — 5 November 2026

The inventory is 63 scenes, adding `totals` and `totals-error`. Each language now
has 19 section files, with a dedicated `totals.ftl`. Totals scenes contain fixed
invented complete-view results; choosing an unsupported synthetic computation
returns a clearly labeled mock failure and never calculates over displayed rows.
The final 1,008-combination matrix passed; together with the final 197 functional
checks this establishes 198 UI checks.

German/de-DE light/dark Totals and Totals-error frames were exported and opened
at 1000 × 680 logical pixels, scale 1.25, using macOS offscreen GPU rendering
and Windows keyboard conventions. Artifacts remain ignored in
`.cache/ui-totals-review/`. Selected toggle outline, real column widths, bold
numeric alignment, reachable overflow totals and retained error controls were
reviewed. Final error frames were re-exported after removing duplicate mock text.
No application window opened. The four viewed Microsoft references establish
short-table placement and operation choices; adaptive overflow placement remains
provisional. See the [feature contract](DATASHEET_TOTALS.md).

## Visual SELECT design — 5 November 2026

The inventory contains 66 scenes. The new `query-design`,
`query-design-tables` and `query-design-error` scenes render authored synthetic
drafts without querying a database. The dedicated `query-design.ftl` brings each
locale to 20 sections. Run and Add Tables have original generated SVGs, bringing
the icon inventory to 52 concepts and 208 themed/disabled files.

Six German light/dark PNGs were exported and opened at 1000 × 680 logical points,
scale 1.25 (1250 × 850 physical pixels), with `de-DE` regional formatting on the
macOS offscreen renderer using Windows UI conventions. Actual Microsoft source
card/QBE and Show Table images were reopened for comparison. Explicit vertical
card layout and a bounded upper pane fix a rendered horizontal-field overflow;
a 900 × 580 interaction check now observes field positions and visible criteria.
The table chooser uses a full-width bounded list and right-aligned Add/Close.

The full 66 × eight × two drawing matrix passes (1,056 combinations). Native
window-manager behavior and Windows Access interaction remain unverified; joins
use the documented context-menu workflow rather than native drag-and-drop.

## Find and Replace — 5 November 2026

The current inventory is 68 scenes. `replace` and `replace-error` add the
modeless Find/Replace tabs, literal replacement input, explicit Review/Apply
explanation and unavailable atomic Replace All. These are synthetic controls;
the preview never verifies a native match or manufactures an edit capability.
Active Find/Replace carets use the renderer's bounded animated-scene frames.

All 202 UI tests pass, including 68 scenes × eight locales × two themes
(1,088 combinations). Four German light/dark replacement and error PNGs were
exported and opened at 1000 × 680 logical points, scale 1.25 (1250 × 850 physical
pixels), using `de-DE` on the macOS offscreen renderer with Windows keyboard
conventions. Inputs, tab labels, right-side buttons and error reports remained
visible. The actual Microsoft Find dialog image was reopened; it depicts only
the Find tab, so the replacement panel remains a documented visual adaptation.
No native window or Windows Access interaction was exercised.

## Compact shell, record strip and full-tab previews — 5 November 2026

The inventory is 74 scenes. `ribbon-create`, `ribbon-external-data`,
`ribbon-database-tools`, `ribbon-help`, `ribbon-table-fields` and `ribbon-table`
show the six newly selectable synthetic tabs. Their grouped commands are disabled
and cannot dispatch backend work. Existing Home and Design commands retain their
real service routes. The new panels are representative visible command previews;
individual dropdowns and native behavior are not fully reproduced.

The title starts with the red database mark and TableCraft, followed by spaced
Quick Access controls. Open uses the existing file chooser; customization changes
only session visibility. Save/Undo/Redo remain explicitly unavailable document
services. The source path stem supplies the first document name and Database is
the generic kind label. Both ACE 16 storage families use the Access 2016 title
convention; raw Ace2016/Ace2019 metadata remains distinct. Currency's System locale
choice includes its resolved regional currency code, independently of UI language
and a field's native currency format.

The record strip uses distinct First/Previous/Next/Last/New icons, an editable
record position, checked count, filter state and search. Unknown complete counts
show `?`; a loaded prefix is not a total. Existing page controls and full filter
counts remain in Page tools. Search currently opens the existing Find workflow;
in-place Access quick-search parity is not qualified. Status views use separate
datasheet/ruler geometry.
The zoom track has a narrow handle and no redundant label, with 100% centered.
Home Zoom presents its body first and Font/OK/Cancel below; existing read-only,
Copy and reviewed-edit boundaries remain explicit.

Tables can collapse without changing selected objects or saved-query visibility.
The smaller object-tab X retains its original hit target. Native datasheets append
a disabled Click to Add header after stored fields. Its blank body is outside
Data, selection, copying, sorting, totals and row identity. Field creation is not
implemented by this placeholder. Wide tables reveal it through horizontal scroll.

The original artwork inventory is 103 concepts / 412 variants. Dark strokes and
accents are brighter; neutral disabled Ribbon artwork keeps its opacity while
commands retain disabled input/accessibility state. Font dropdown chevrons use
widget geometry rather than unsupported font characters.

Across the coordinated gate and focused follow-ups, all 207 UI and 63 desktop
tests pass, including the final 74 × eight × two matrix (1,184 combinations).
Strict UI/desktop Clippy, workspace formatting, local documentation links,
dependency boundaries and all 412 manifest hashes were checked.

Light/dark Home, Zoom, Options, Query Design and all six new tab PNGs were opened
at 1600 × 900 logical pixels, 1× scale, with en-US regional policy. German dark
Home and Zoom were also opened at 900 × 580 and 1.25× (1125 × 725 physical pixels).
All used macOS offscreen rendering with Windows keyboard conventions; no native
window opened. The retained Home and published Zoom images were reopened for
comparison. Matching Access captures do not exist for the six added panels, dark
mode or Options, so those remain visual adaptations. These checks establish
headless presentation and existing service routing, not Windows Access parity.

## Table Design grid and property inspection — 5 November 2026

The retained Table Design capture was reopened for the selector gutter, column
proportions, full-width divider and lower General/Lookup property area. The grid
keeps actual field selection separate from inert blank rows. Its divider supports
dragging and focused Up/Down keys; F6 enters the current field or a read-only
property value. Selected properties provide contextual help. Lookup remains
explicitly uninspected, without inferred defaults or primary-key artwork.

Keyboard Copy publishes the complete focused observation, including text clipped
in the cell, subject to a 1 MiB ceiling. Explicit text selections keep normal
subset-copy behavior. Copy failures remain visible; schema replacement cannot
retarget an old property focus. These controls inspect metadata and never edit
the schema or evaluate stored expressions.

`design-long` adds 66 synthetic declarations, long literal metadata and mixed
observation states. `design-uninspected` contrasts missing, absent, uninspected
and unsupported properties. Both use the existing metadata model; no database
service or native behavior was added.

Local offscreen review uses en-US light/dark at 1600 × 900 logical pixels and
German dark at 900 × 580 logical pixels, 1.25× scale, on the macOS GPU renderer.
Artifacts remain ignored under `.cache/ui-table-design-review/` and
`.cache/ui-table-design-minimum/`. These renders do not qualify native window,
assistive-technology or Windows Access interaction behavior.

## Query Design layout follow-up — 5 November 2026

The actual published criteria, join-line and Show Table images were reopened for
this pass. Source cards now have compact header bands and full-width field rows;
only explicit existing join edges are drawn. A full-width divider supports
dragging and focused Up/Down keys. The lower QBE sheet uses ruled cells, centered
Show checkboxes and inert blank columns outside the draft model. Field expressions,
sorts and AND/OR criteria retain the existing bounded local edit and explicit
canonicalization/Run workflow. Changing layout never builds or executes SQL.

Add Tables now follows the reference's tabs, list and right-aligned footer.
Queries and Both remain disabled with an explanation because this source picker
currently supports only local user tables. Opening the dialog stays metadata-only;
Add and target-bound double-click retain their existing service requests.

`query-design-empty` shows an authored empty editor without invented sources or
results. `query-design-wide` has 32 bounded synthetic projections, eight criteria
rows, a hidden criterion column and an explicitly authored two-source join. These
are presentation fixtures, not evidence of native Access execution.

Offscreen review used eight en-US frames at 1600 × 900 logical pixels, 1×,
and six German light/dark frames at 900 × 580 logical pixels, 1.25×, on the
local macOS GPU renderer. Artifacts remain ignored in
`.cache/ui-query-design-polish/` and `.cache/ui-query-design-polish-minimum/`.
The review caught and corrected a blank-label checkbox offset and translated
Ribbon-caption overlap. Native window checks remain suspended.

The final UI gate passed all 218 tests, including 78 scenes × eight languages ×
two themes (1,248 drawing combinations). The earlier host batch passed all 63
desktop tests. Strict UI/desktop Clippy, formatting and dependency/documentation
checks passed. Interaction cases preserve full OR rows and whole oversized-input
refusal, exact Add Tables requests, bounded double-click targeting, blank-cell
inertness and keyboard splitter movement without query actions.

## Ribbon menu affordances and query command previews — 5 November 2026

The actual retained Home image was reopened for menu indicators. View, Selection,
Advanced and Go To now share a menu-aware renderer. Small commands reserve a
separate arrow slot; large menus reserve space below their complete translated
label. Plain Run/Find/Zoom actions do not acquire a false dropdown contract.
Menu accessibility retains enabled state and the actual popup's expanded state.

The synthetic Query Design Ribbon adds disabled Builder, Totals, Parameters and
Property Sheet commands. They have no accessible Click/Focus action, do not
dispatch even after forged activation, and are absent from the ordinary host.
The existing View, Run and Add Tables actions retain their original workflows.
Parameters uses original query-panel/control artwork, with light/dark and neutral
disabled variants. The generator and manifest now describe 104 concepts and 416
SVGs. No backend functionality or query-builder capability was added.

Microsoft's [basic-query training](https://support.microsoft.com/en-us/access/training/video-create-basic-queries),
[query introduction](https://support.microsoft.com/en-us/access/introduction-to-queries) and
[lookup query guidance](https://support.microsoft.com/en-us/access/using-lookup-and-multivalued-fields-in-queries)
support the command/group associations. No complete modern Query Design Ribbon
capture is retained; its added grouping and density remain provisional. The
private Home capture supplies light-layout evidence, not dark or native
interaction qualification.

Offscreen review covered eight frames: en-US light/dark Home and Query Design
at 1600 × 900 logical pixels, 1×, and German light/dark versions at 900 × 580
logical pixels, 1.25×, on the local macOS GPU renderer. Ignored artifacts are
in `.cache/ui-ribbon-menus/` and `.cache/ui-ribbon-menus-minimum/`. The Parameters
icon remains distinct from the adjacent Property Sheet and Builder artwork at
actual small-command size. Native window checks remain suspended.

The coordinated final gate passed 220 UI tests and 63 desktop tests, including
all 1,248 scene/language/theme combinations. Strict UI/desktop Clippy, formatting,
dependency/documentation checks and all 416 manifest hashes passed. This evidence
qualifies the local shared presentation and mocked dispatch boundaries; it does
not qualify native Access interactions or backend operations represented by
disabled commands.

## Startup, capability-aware footer and expanded Ribbon — 5 November 2026

`startup`, `startup-open` and `templates` extend the synthetic inventory to 81
scenes. Startup has no database, no document Back action and no inactive view or
zoom controls. File/Open, Options and About can return to startup; File pages
with an open database return to the current workspace. The mock New page and
unavailable file commands perform no creation, save, print or account operation.
Recent history stays explicitly unavailable rather than displaying invented
user files. The original manual path/password opening controls remain working.

Footer view buttons now require an admitted change to another view of the exact
active object. Percentage zoom requires a visible datasheet with columns, even
when it has zero records; design-only, startup, Backstage and unloaded surfaces
hide the section. This does not change the separate cell-value Zoom dialog.

The Ribbon pass extends visible mock groups and command artwork throughout the
covered tabs. See the [explicit inventory](RIBBON.md) for current coverage and
remaining native galleries/keyboard/capture qualification. All added command
previews and group launchers remain disabled and have no dispatch authority.

The mock Home Select/Refresh All/Zoom popups delegate only to existing commands;
opening a menu alone does not run an action. Unsupported bulk selection and
refresh-all entries remain disabled. Group captions and launchers have separate
paint bounds, with a shared compact command baseline for two-line menus.

Final offscreen review exported 26 en-US light/dark frames at 1600 × 900 logical
pixels, 1×, covering startup, File/Open, New and all currently selectable Ribbon
surfaces. Eight German frames at 900 × 580 logical pixels, 1.25×, cover startup,
File/Open, Home and Query Design. They were rendered on the local macOS GPU
without native windows. Ignored artifacts are in `.cache/ui-startup-ribbon/` and
`.cache/ui-startup-ribbon-minimum/`.

The final UI gate passed all 224 tests, including 81 scenes × eight languages ×
two themes (1,296 drawing combinations). The host batch passed all 63 desktop
tests. Strict UI/desktop Clippy, formatting, dependency/documentation checks and
all 536 original SVG hashes passed. Actual interaction tests cover meaningful
startup return paths, hidden unusable footer controls, mock menu delegation,
whole disabled-command refusal and separate caption/launcher geometry. These
checks do not establish native Access compatibility or implement disabled tools.

## Schema type labels and translated File rail — 5 November 2026

All eight Design catalogs now distinguish declared presentation names, reader
carrier descriptions and host-authored Field Size summaries. Existing synthetic
scenes use these labels without changing their source metadata or stored text.
Unknown labels stay literal; Native Details keeps exact diagnostic identifiers.
See the [schema label contract](DESKTOP.md#localized-schema-presentation-labels).

File rail width is measured from the complete translated interface labels, with
separate allowance for cell padding, the panel separator and configured scroll
gutter. This preserves wording such as German Save As instead of abbreviating
it. The minimum/maximum width remain bounded and existing navigation is unchanged.

Offscreen review uses all eight languages in light/dark Design at 1600 × 900
logical pixels, 1×. German and Japanese Design/File/Open also use 900 × 580 logical
pixels at 1.25×. Artifacts remain ignored in `.cache/ui-type-labels/` and
`.cache/ui-type-labels-minimum/`; the local renderer is macOS. Native windows
remain suspended and these images do not qualify Windows Access interaction.

All 227 UI tests passed across the batch and focused follow-ups, including the
final 1,296 scene/language/theme matrix. Strict UI/desktop Clippy, formatting and
dependency/documentation checks passed. Review covered 16 Design frames at
1600 × 900 and eight compact German/Japanese Design/File frames at 900 × 580,
1.25×. The full-label regression pays the actual panel separator reservation
rather than weakening the non-elision check.


## Normal-host Ribbon visibility — 5 November 2026

Normal and synthetic hosts now share the complete Home strip, including Text
Formatting, Cut, Format Painter, Save, Spelling, More and both group launchers.
Unavailable controls expose localized “Not available yet” tooltips and accessible
descriptions. Native captions Paste, New and Delete retain the existing narrow
reviewed workflows; normal Replace still requires its actual capability.
Main tabs and contextual Query Design groups also remain visible outside mock mode.

The resource-free offscreen renderer accepts `TABLECRAFT_PREVIEW_HOST=normal` to
use synthetic data with the normal presentation flag. It opens no database or OS
window. Set a separate output directory to distinguish these observations:

```sh
TABLECRAFT_PREVIEW_HOST=normal TABLECRAFT_PREVIEW_SCENE=datasheet \
TABLECRAFT_PREVIEW_WIDTH=1600 TABLECRAFT_PREVIEW_HEIGHT=900 \
TABLECRAFT_PREVIEW_THEME=dark TABLECRAFT_PREVIEW_DIR=.cache/ui-previews/normal-ribbon \
cargo run -p tablecraft-ui --example render_preview
```

The retained Windows Access Home image and the user's comparison were reviewed.
Normal-presentation light/dark frames were rendered offscreen on macOS at
1600×900, 1×, with Windows chrome emulation. A German dark frame used 900×580
logical points at 1.25×; the overflowing Ribbon remains horizontally scrollable.
These renders establish visible coverage, not native Access interaction parity.
Native window verification remains suspended.

Verification: the selected desktop suite passed all 63 tests. The UI batch passed
229 tests, including the 1,296 scene/language/theme matrix; its new Home inventory
test initially selected both Quick Access and Ribbon Save. After selecting the
Home control explicitly, that focused test passed, covering all 230 UI tests
across the batch and follow-up. Strict UI/desktop Clippy, formatting, documentation
links and dependency boundaries passed. Disabled formatting controls have explicit
names/values and reject unsolicited accessibility activation. Existing Copy,
record selection, refresh, editing and query workflows retain their checks.


## Compact Home Ribbon — 5 November 2026

The default 1280×820 normal-host Home frame now fits the complete English strip.
View/Zoom command widths and caption gutters are tighter; font selectors and
formatting icons are compact, with six visible subgroup dividers across the two
formatting rows. Refresh All's chevron is beside All rather than below the whole
caption. Its caption lines are centered. Delete opens a real menu before the
existing Delete row review action; changed target/publication/capability closes
its old menu. Native layout evidence comes from the retained Home capture, not an
opened Delete-menu capture.

Headless regressions inspect actual command bounds, divider geometry and caption
arrow placement at 1×, 1.25×, 1.5× and 2×. The default-size light/dark frames were
rendered offscreen on macOS with Windows chrome emulation. Other languages can
still overflow; existing pointer scrolling and focused-command reveal remain.
An attempted keyboard extension to egui's nonfocusable native scrollbar did not
pass its focused test and was excluded. No keyboard-scrollbar claim is made.

Final verification passed all 234 UI tests (including the 1,296 scene/language/theme
combinations), all 63 desktop tests, strict selected Clippy and formatting. Link
and dependency-boundary checks passed. A 900×580 German dark frame at 1.25× also
retained complete translated captions with pointer overflow; native window checks
remain suspended.


## Ribbon display states and command discovery — 5 November 2026

`ribbon-collapsed` retains the tabs and expands the document's available height;
`ribbon-temporary` overlays the ordinary commands without moving the records.
Both synthetic scenes remain resource-free and can exercise normal presentation
with `TABLECRAFT_PREVIEW_HOST=normal`. The trailing control, Ctrl+F1 and tab-owned
pointer pairs change only session UI state. Pin restores the expanded strip.
The source contracts and uncaptured Access interaction limits are in
[Ribbon coverage](RIBBON.md#expanded-tabs-only-and-temporary-display).

The full selected batch passed 241 UI tests, including the 83-scene × eight-locale
× two-theme matrix (1,328 combinations), and all 63 desktop tests. An additional
rapid-click case reproduced a wrong toggle after clicking Collapse followed by
Home twice; typed same-tab pairs fixed it without accepting the prior control's
click as part of the pair. All seven focused display tests passed afterward,
covering all 242 UI cases across the batch and follow-up. Strict selected Clippy,
formatting, documentation links and dependency boundaries passed.

Focused tests cover actual Ctrl+F1/tab clicks, child-menu Escape ownership,
outside record selection, F6 dismissal, object changes, Backstage/modal guards,
working Refresh dispatch, pinning and loaded-row identity. An English/German
actual hover test also verifies translated names on icon-only commands and the
unchanged unavailable message. No new native write or query functionality was added.

Default 1280×820 normal-host collapsed/temporary frames were rendered offscreen
in light and dark themes on macOS with Windows chrome emulation at 1×. The
expanded Home strip still fits that window; a German temporary frame used
900×580 at 1.25× with horizontal overflow. Native app windows were not opened.


## Caption chevrons, font catalog and replacement artwork — 5 November 2026

View/Paste/Zoom arrows now follow the caption instead of the shared command
bottom; the geometry regression observes all three plus Refresh All's inline
arrow. Family and size selectors use equal bounds at 1×, 1.25×, 1.5× and 2×,
with a seven-point second-row gap. An initial offscreen frame exposed separators
stretching the top row, so its height is explicitly bounded before layout. The
complete English strip retains its default-window width and height limits.
Refresh All and Format Painter now have original stacked-record/refresh and
broad-bristle artwork; all 536 generated icon variants decode successfully.

Fontique discovers platform families once in the desktop host. The local macOS
headless probe observed 451 system names and 455 merged families, retaining the
four bundled families. Its cache retains one shared family allocation. This is
local discovery evidence, not Windows/Linux qualification. The pure UI catalog
admits bounded names and browses virtualized rows; a 500-family regression checks
one scrollbar and visible-row rendering. Applying font formatting is unavailable;
Selawik stays selected and no system font binary is imported into egui.

Paste Special and Paste Append are visible disabled choices. Paste text uses the
existing exact-target review intent. The first menu approach tied clipboard focus
to a disappearing/disabled Ribbon control; the final bounded UI intent focuses
the actual rendered cell first. A current-frame cell stamp avoids replaying egui
interaction through `Context::read_response`. Normal and temporary Ribbon tests
retain delayed clipboard ownership and the original literal payload without
weakening source/focus checks or requesting a remembered widget ID.

The full batch passed 246 UI and all 64 desktop tests. Its combined menu case
initially selected the same row twice across Paste/Delete subcases; after making
that precondition actually change DeleteTarget, the focused case passed. A new
large-catalog case also passed, covering all 248 UI cases across batch/follow-ups.
Final strict selected Clippy, formatting, documentation links and dependency
boundaries pass. CLI normal dependencies exclude Fontique; its CLI-specific
license bundle is unchanged. A future desktop archive needs desktop dependency
notices. No native app windows were opened.

Normal-host offscreen light/dark Home frames were reviewed at 1280×820, 1× on
macOS with Windows chrome emulation. The icon contact sheet also reviewed light,
dark and disabled variants at 16, 28 and 56 pixels. Native reference evidence
remains the retained Windows Access Home image. Font-picker layout is a UI
adaptation without a retained Access picker capture.


## Font-dropdown search — 5 November 2026

The requested search field is the first dropdown item and receives focus on open.
Names filter case-insensitively as text changes; clearing restores the catalog,
empty results have a localized message and reopening starts with an empty filter.
The search is capped at 128 characters and stays above the virtualized list.
Applying font formatting remains unavailable. Search labels and empty-state text
are translated in all eight Ribbon catalogs.

Four focused font tests and four localization tests pass, plus strict UI Clippy
and formatting. Actual input tests cover English/German focus, field clicks that
keep the dropdown open, filtering, empty results, clear and reopen. The existing
500-family test retains one scrollbar and visible-row rendering. No broader
backend or desktop suite was rerun for this presentation-only change.

Offscreen normal-host light/dark frames at 1280×820, 1× on macOS with Windows
chrome emulation were reviewed with a `noto` filter. Use the existing renderer
with `TABLECRAFT_PREVIEW_SCENE=datasheet` and
`TABLECRAFT_PREVIEW_FONT_SEARCH=noto`; output uses the `-font-search` suffix.
Standalone previews use bundled font names. This requested picker extension has
no retained Access capture, and no native app windows were opened.


## Parameter input guards and settings labels — 5 November 2026

Saved-query parameter prompts now reject oversized Text, Paste and IME insertions
whole before editing/layout. The existing 1 MiB aggregate admission includes names,
kinds and all other literals; it is not reduced to the standard small editor's
64 KiB scalar allowance. The old staged value and committed parameters/results
remain unchanged on rejection. The existing input-limit diagnostic stays visible
and OK/Enter refuse until an actual text/type/NULL correction. Other editor
profiles retain their previous limits through the shared helper's default entry.

Actual-widget tests cover mixed same-frame events, delayed correction and the
exact 1 MiB boundary followed by one extra byte. A separate actual Cancel→pointer
value-focus plus oversized paste in one frame also passes unchanged production;
the guard already sees egui's resolved focus before editing. This test checks
both the real focus handoff and unchanged literal/diagnostic/refused confirmation.

Language/date/time/currency selectors now reference their existing visible label
nodes. German/Japanese AccessKit tests resolve each by its setting name while
retaining values, locale, loaded rows and an empty action queue. This does not
establish native screen-reader traversal. Options remains an uncaptured Access
layout adaptation; parameter layout retains its recorded public reference.

The font-popup workspace regression also passes actual typing/clipboard paste,
F6 ownership, nested/parent Escape while busy, outside record clicks and object
switching without SQL/native-selection mutation or database actions. No new
backend functionality is supplied by this slice.

The selected batch passed all 253 UI and 64 desktop tests, including the
1,328 scene/language/theme matrix; the additional focus-acquisition regression
then passed, covering all 254 UI cases across the batch/follow-up. Strict selected
Clippy, formatting, links and dependency guards passed. Four normal-host Options
and saved-parameter frames were rendered offscreen in light/dark at 1280×820, 1×
on macOS with Windows chrome emulation; representative light Options/dark prompt
frames were inspected. No native app windows were opened.

## Declared UPDATE parameters — 8 November 2026

The existing scratch parameter prompts now precede qualified UPDATE review.
No prompt or warning layout was redesigned. The retained Microsoft parameter
reference (`ac-enterparametervaluedialogbox.jpg`, 233 × 123 pixels) was reopened;
its original Access build, platform and display scale remain unknown. No matching
Access UPDATE warning capture is available, so that warning remains an adaptation.

Two current offscreen frames in the ignored
`.cache/ui-previews/query-update-parameters-20261108/` directory were rendered on
macOS ARM64 using the normal host with Windows input emulation:

| Surface | Locale/theme | Logical size | Scale |
| --- | --- | --- | --- |
| Scratch parameter prompt | en-US/light | 1280 × 820 | 1× |
| Reviewed UPDATE warning | de/dark | 900 × 580 | 1.25× |

The shared UI gate passes 505 tests, including prompt confirmation, original
allocation transfer, changed-input/stale-source refusals and all existing preview
scenes. Desktop passes 132 tests, including a real parameterized UPDATE through
prompt, confirmation, save and fresh reopen. These are headless observations;
no native window was launched and no Windows/Access comparison is claimed.

## Saved Short Text fields — 8 November 2026

`TABLECRAFT_PREVIEW_FIELD_ADDITION` accepts `text-menu`, `text-name`,
`text-close`, and `text-review` with the datasheet scene. These source-free
scenarios use the shared field-addition state, explicit Short Text declaration with capacity 255 and compression enabled, and normal presentation gates. They supply no native review
capability, database, journal or SaveWorker. Existing
`TABLECRAFT_PREVIEW_NUMBER_COLUMN` modes and output names remain supported;
selecting both settings at once refuses.

Eight [offscreen frames](../../tests/results/schema/field-addition-presentation-2026-11-08.json)
were rendered and visually inspected: English/light at 1280×820 logical points,
1×, and German/dark at 960×640, 1.25× (1200×800 pixels). Each configuration covers
the complete gallery, header naming, close confirmation and pending review.
Paint-bound assertions pass. Pending review advances fixed frames because its
spinner deliberately requests repaints; an initial idle-wait failure is retained
separately from the corrected renders.

The actual retained Windows Access Home/datasheet capture was reopened at
1920×1141 pixels inside VirtualBox, with unknown display scale. It informs the
trailing header and surrounding chrome. No matching expanded gallery, saved-field
naming, close or review capture exists; those remain adaptations. Narrow German
Ribbon commands remain reachable through horizontal scrolling. No native windows
were opened, and these captures establish no native save or Access pixel parity.

```sh
TABLECRAFT_PREVIEW_HOST=normal TABLECRAFT_PREVIEW_SCENE=datasheet \
TABLECRAFT_PREVIEW_FIELD_ADDITION=text-menu TABLECRAFT_PREVIEW_LOCALE=en-US \
TABLECRAFT_PREVIEW_THEME=light TABLECRAFT_PREVIEW_WIDTH=1280 \
TABLECRAFT_PREVIEW_HEIGHT=820 TABLECRAFT_PREVIEW_SCALE=1 \
TABLECRAFT_PREVIEW_DIR=.cache/ui-previews/field-addition-text \
cargo run -p tablecraft-ui --example render_preview
```

## Saved Design field staging — 9 November 2026

The normal-host offscreen renderer now accepts these modes with
`TABLECRAFT_PREVIEW_SCENE=design`:

| `TABLECRAFT_PREVIEW_FIELD_ADDITION` | Visible state |
| --- | --- |
| `design-blank` | First blank saved-table Name/Type row |
| `design-name` | Pending Short Text name |
| `design-number-name` | Number chosen through the real type picker, with a pending name |
| `design-menu` | Expanded type picker; unsupported declarations remain disabled |
| `design-duplicate` | Existing field name entered as a proposal; no native review is invented |
| `design-review` | Pending review and cancellation controls |

These scenes explicitly provide source-free positive Number/Short Text facts to
the same shared widgets. They do not authorize native writes, instantiate a
worker, assign a stored field number or qualify an actual source. The existing
[normal-host save tests](DATABASE_CREATION.md#saved-design-blank-row-addition) cover
real backend review, journaled publication and checked reopening separately.

The retained Windows Access Table Design capture was opened again for its blank
Name/Type row, selector gutter and separate Field Properties pane. Its guest
scale is unknown. No retained Access capture establishes the new pending-field
message, type-picker popup or review modal; those surfaces are adaptations.

Resolve translations and other egui Context reads before `widget_info` callbacks.
That callback can already hold the accessibility Context write lock; translating
inside it caused a real nested-lock failure in the initial Design test batch.
The corrected callbacks retain the same accessible names without nested Context
access.

Six final frames were rendered and opened on macOS ARM64 with the offscreen GPU
renderer: English light Short Text and dark Number at 1280 × 820 logical pixels
(1×), Russian dark type picker and German dark duplicate proposal at 860 × 640
(1×), Japanese light pending review at 860 × 640 (2×), and English light blank
row at 640 × 480 (1×). The new name/type controls, pending-property message and
review controls remain visible. Compact Design uses the existing horizontal
Ribbon/grid and vertical property scrolling; the frame does not claim that all
columns or properties fit simultaneously. Source-specific generated fields stay
unchanged above the pending row. The initial frames exposed a misleading read-only
caption on qualified ADD-only sources; the final frames use the observed ADD
caption while unsupported sources retain read-only wording. No native window
or Windows/Access interaction was used for these checks.

## Fitted field-name proposals — 9 November 2026

`TABLECRAFT_PREVIEW_FIELD_RENAME=grow-name` and `shrink-name` use an explicit
source-free fitted-ASCII observation through the same shared editor. The retained
`unsupported` mode deliberately supplies a same-width observation: its longer
proposal remains visible and cannot dispatch a review. These facts are distinct;
the new modes do not change the meaning of the old source restriction. None
creates a native candidate, review capability, worker, file or journal.

Five frames were rendered and opened on macOS ARM64 with the offscreen GPU
renderer: English light growth and dark shrink at 1280 × 820 logical pixels/1×,
German dark growth and the English light same-width refusal at 860 × 640/1×, and
Japanese light shrink at 860 × 640/2×. The actual name input and localized policy
message fit alongside the separate cancellation control. Compact layouts retain
the complete Ribbon through horizontal scrolling. Original synthetic schema
names remain unchanged behind the proposals.

The retained Windows Access Datasheet and Table Design screenshots were opened
again; guest scale is unknown. There is no retained Access rename editor/status
reference, so these remain adaptations, not pixel or native interaction parity.
The initial shared UI batch rejected two new tests because their source reply
preceded any bound inspection request; corrected setup retains the production
identity checks, and all 25 field-rename UI cases pass. Native persistence and
independent image/recovery checks are separate evidence.

## Populated field-name proposals — 9 November 2026

`TABLECRAFT_PREVIEW_FIELD_RENAME=populated-name` supplies three source-free rows
with Number values 42, NULL and -7 to the existing fitted-name editor. The
proposal leaves the synthetic schema unchanged; assertions retain all rows,
explicit NULL identity, the active object and revision, and review availability.
This is presentation evidence, not a native source proof or save capability.

Four frames were rendered and opened on macOS ARM64 using the offscreen GPU
renderer: English light and dark at 1280 × 820 logical pixels/1×, German dark at
860 × 640/1×, and Japanese light at 860 × 640/2×. The header input, numeric rows,
explicit NULL marker, policy message and cancellation control remain visible.
Compact layouts preserve the complete Ribbon through horizontal scrolling.
The retained Windows/VirtualBox Access Datasheet capture was opened again;
its guest scale is unknown. No retained capture establishes the rename editor
or policy message, which remain TableCraft adaptations. No native window was
launched. Native persistence and independent reader observations are recorded
separately in the [field-rename contract](../access/writes/FIELD_RENAME.md).


## Native field-count viewport — 10 November 2026

The 255-field draft keeps its absolute visible viewport across horizontal
scrolling. Empty row rules cover the grid at both ends; manual wheel input over
an ordinary header releases the trailing add control's focus. At the native
field-count boundary, the disabled add control never becomes a field or receives
a forced focus/scroll request. Hidden initial-record cells retain their exact
input without copying it for offscreen editor layout.

The affected 154 shared draft/insertion tests pass, alongside all 42 builder
tests. Four English light/dark first/last frames were rendered and opened
offscreen at 1280 × 820/1× on macOS ARM64, with Windows keyboard conventions
and normal presentation gates. The retained Windows/VirtualBox Datasheet capture
was reviewed for row rules; its guest scale is unknown. No Access capture
establishes the maximum-count status message. The complete Ribbon remains
present. No native window was launched.

The [presentation receipt](../../tests/results/schema/native-field-count-presentation-2026-11-10.json)
pins the synthetic frames and their scope. Database creation, row saves and
Microsoft Access compatibility require their separate evidence.

## Reviewed schema SQL — 11 November 2026

Sixteen normal-host frames were rendered and directly opened at 1280 × 820
logical pixels, 1×, on macOS 14.7.2 ARM64. English and German light/dark scenes
cover CREATE TABLE, DROP TABLE, DROP COLUMN and the saved-but-not-reopened state.
The three review dialogs show actual typed effect facts, the complete
confirmation, No/Nein focus and explicit Yes/No. German confirmations wrap within
the dialog. The complete Ribbon remains expanded; its existing horizontal
scrollbar handles the wider German labels without removing commands.

A known-AFTER read warning preserves the SQL and previous results, explicitly
says not to repeat the query, and exposes **Retry reopening** while normal Run is
disabled until the guarded read succeeds. Its neutral result explanation does not advise rerunning SQL. The initial render exposed that
contradiction; the initial images and their hashes remain separate from the
corrected final set. The sandbox's first GPU attempt failed with `No adapter
found`; the headless GPU rerun succeeded without launching a native window.

The [immutable receipt](../../tests/results/schema/reviewed-schema-sql-gui-2026-11-11.json)
pins all sixteen final frames, original attempts, test logs and their scope.
The current 739 shared-UI tests and all five schema desktop cases pass, including
disabled Run/no worker dispatch while awaiting the guarded read. An earlier
26-case desktop action/parameter baseline also passed. The later desktop aggregate
retains one separate implicit-parameter failure; it is not reported as green.
The final renderer and images include the copy and dispatch corrections. The
desktop cases use actual runtime save capabilities and independent whole-image
oracles, separately from synthetic appearance fixtures.

The retained 1920 × 1141 Home/Ribbon image provides surrounding context only
(Windows/VirtualBox, unknown guest scale). No local Access SQL editor, schema
warning or save-result capture establishes exact parity for these surfaces. The
dialogs remain explicit adaptations; offscreen checks are not Windows/Access
execution or full SQL compatibility evidence.

## UNIQUE LONG index review — 12 November 2026

The `query-schema-unique-index-review` scene supplies inert typed UNIQUE facts
to the actual shared schema warning. It keeps the normal complete Ribbon,
ScoreUnique/Archive/CopiedScore/DESC identity, explicit UNIQUE policy and its own
confirmation rather than the ordinary-index wording. No/Yes retain their actual
widget behavior; schema population is not a changed-row count. The existing
ordinary-index scene stays distinct.

Four English/German light/dark offscreen frames were rendered at 1280 × 820
logical pixels, 1×, on macOS 14.7.2 ARM64, and directly inspected by the root
reviewer. Table/index/field/direction, uniqueness/NULL policy, existing population,
warning and Yes/No remain fully visible in all four dialogs. The complete English
Ribbon fits; German retains the existing horizontal Ribbon scroll rather than
removing rightmost groups. These are normal presentation gates over inert facts.

The first sandbox attempt failed before rendering with no GPU adapter. The same
release binary then rendered through headless Metal outside the sandbox, without
opening a native window. The
[combined checkpoint](../../tests/results/queries/unique-like-context-workflows-2026-11-12.json)
pins successful frame/binary hashes, the retained initial failure and the direct
review observations. Its renderer uses production source e9875bb1f; subsequent
143d6af03 changes repair tests only, and the scene-source freshness check passed.

The actual retained Home/datasheet reference was opened for the
Ribbon/workspace context. No retained Access UNIQUE warning or dark-mode capture
establishes this dialog; it remains a TableCraft adaptation. No native window
was opened for this offscreen verification.
