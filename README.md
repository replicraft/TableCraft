# TableCraft

A cross-platform Microsoft Access reimplementation in development, targeting
faithful native MDB/ACCDB behavior and familiar Access workflows. The CLI supports
bounded browsing and queries; the desktop UI and general native editing are
still in development.

Current work targets full native CRUD and Access queries for Access 97–2019:
Jet 3/4 and ACE 12, 14, 15 and 16. Implementation is still partial.
SQLite and `.tcraft` projects are paused, including Python automation and project
conversion. The [product direction](docs/decisions/0003_ACCESS_BEHAVIORAL_PARITY.md)
sets the target for Access workflows, defaults, restrictions and documented quirks.

## Compatibility and planned tiers

| Format | Current support | Planned tier |
| --- | --- | --- |
| ACE 16 `.accdb` · Access 2016 and later | Bounded reads and queries; restricted journaled writes | **Tier 1:** full native CRUD and queries |
| Jet 4 `.mdb` · Access 2000–2003 | Bounded reads and queries; qualified offline Int32 updates | Tier 1 |
| ACE 12 `.accdb` · Access 2007 | Bounded reads and queries | Tier 1 |
| ACE 14 `.accdb` · Access 2010 | Bounded ordinary table reads; advanced variants need qualification | Tier 1 |
| ACE 15 `.accdb` · Access 2013 | Not separately qualified; support follows the actual stored profile | Tier 1 |
| Jet 3 `.mdb` · Access 97 | Header recognition | Tier 1; reads, writes and queries planned |
| Jet 1/2 `.mdb` · Access 1/2 | Not implemented | **Experimental:** optional read-only research |

Tiers describe planned priorities, not completed compatibility. ACE 16's long-term
target is 100% compatibility; native Access qualification remains pending. VBA
execution is deferred. Runtime/compiled databases and bounded template/deployment
packages use their [documented read profiles](docs/COMPATIBILITY.md).

## Install

Packages are being prepared for the first
[release](https://github.com/replicraft/TableCraft/releases), on x64 and ARM64:

| Platform | Desktop packages |
| --- | --- |
| Windows | MSI installer and portable ZIP |
| macOS | Custom DMG and portable archive |
| Linux | DEB, RPM, AppImage and portable archive |

The CLI has separate portable archives. Extract `tablecraft` (`tablecraft.exe`
on Windows) onto your `PATH`. Packages include license notices; releases will
include SHA-256 checksums and signed update assets. No release has been published
yet. See [release preparation](docs/development/RELEASING.md) for validation status.

To build from source, install the pinned Rust toolchain and run:

```sh
cargo install --path apps/tablecraft-cli --locked
```

## Use the CLI

```sh
tablecraft --help
tablecraft inspect example.accdb
tablecraft tables example.accdb --count
tablecraft rows example.accdb Customers --limit 25
tablecraft rows example.mdb --all --limit 5
tablecraft query run --database example.accdb 'SELECT TOP 10 * FROM Customers'
tablecraft create new.accdb --blank
```

Omit the table name in `rows` when the database has exactly one user table.

Tables display with borders in terminals and as TSV when redirected. Use
`--format table` or `--format tsv` to choose explicitly. System tables are hidden
from listings by default; add `--show-system` to `tables` or `inspect --catalog`
to include them. Commands that read encrypted
files prompt for a password when needed; `-p` / `--password` is also available.

See the [CLI guide](docs/cli/CLI.md) for saved queries, multivalue fields, encryption,
streaming and resource controls.

Explicit [experimental write-copy commands](docs/access/writes/ENGINEERING_COPIES.md)
provide ACE 16 UPDATE, INSERT and DELETE previews on fresh files. General native
saves remain in development; a separate [journaled BeforeChange profile](docs/access/writes/NORMAL_ACE_BEFORE_CHANGE.md)
supports restricted Int32 and [fixed-scalar updates](docs/access/writes/NORMAL_ACE_FIXED_SCALARS.md).
The [ordinary-content route](docs/access/writes/NORMAL_ACE_ORDINARY_FIXED.md)
also supports fixed updates to qualified tables, with a separate
[fitting Text/Binary route](docs/access/writes/NORMAL_ACE_FITTED.md) and
[restricted row deletion](docs/access/writes/NORMAL_ACE_DELETE.md).
Qualified targets also accept [explicit-row insertion](docs/access/writes/NORMAL_ACE_INSERT.md).

## Desktop preview

Start the native desktop preview with an optional database path:

```sh
cargo run --release -p tablecraft-desktop -- path/to/example.accdb
```

The first desktop slice provides table navigation, bounded datasheets, field
inspection and a SQL editor over existing Access services. It opens a snapshot of
a stable file within its native format bounds; close other writers first. Restricted reviewed offline cell edits are
implemented on macOS/Linux and local-NTFS Windows; actual Windows execution
remains unqualified. General editing, designers and desktop release
packaging remain in development. Interrupted TableCraft saves have an explicit
[Open-time recovery flow](docs/ui/RECOVERY.md). See the [desktop guide](docs/ui/DESKTOP.md).
File → New → Blank database creates an unencrypted ACE 16 ACCDB. Windows
creation uses local NTFS and still requires runtime qualification.
Existing destinations are never replaced. The new file opens with an unsaved
`Table1` draft. Create → Table can repeatedly add tables within qualified ACE 16
layouts, including qualified mixed generated/manual/keyless tables. That is an implementation
boundary; broader native growth and general schema changes remain in development.
The draft suggests an unused `TableN` name. Names, supported types and bounded field
properties can be edited in the initial table's Design view, with new fields
entered directly in its blank Name/Type row. Fields can also be
named in their headers, and a first record can be entered before saving the table.
That record then uses a separate reviewed row save. Create → Table Design starts empty for canonical blank and qualified populated
sources, with supported manual numeric keys or an explicit keyless save. General
schema authoring and native allocation growth remain in development. Windows saves retain an intact retired journal
artifact rather than claiming durable deletion.
Qualified empty ACE 16 tables also support Number or Short Text additions through
Datasheet's Click to Add or Design's blank Name/Type row. Explicit Save uses the
same reviewed schema operation and checked reopen. General column editing remains
in development. See [database creation](docs/ui/DATABASE_CREATION.md) for its limits.
Use `--mock` for [synthetic UI review](docs/ui/PRESENTATION_PREVIEW.md), with
light/dark themes and interface languages under File → Options.

## Documentation

For local agent integration, run `cargo run --release -p tablecraft-mcp -- --root
/absolute/path/to/databases` from an MCP client. The [MCP guide](docs/interfaces/MCP.md)
describes the shared runtime's bounded read, review/apply and recovery workflows.

- [Documentation index](docs/README.md)
- [Compatibility and support tiers](docs/COMPATIBILITY.md)
- [Backend roadmap](docs/ROADMAP.md)
- [Implementation status](docs/IMPLEMENTATION.md)
- [Development](docs/development/DEVELOPMENT.md)
- [Releasing the CLI](docs/development/RELEASING.md)

## License

[Apache-2.0](LICENSE). Distributed builds also include
[generated third-party notices](docs/development/RELEASING.md#generated-notices).
