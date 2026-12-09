# Studio: sokkel-ui's studio example in egui

sokkel-ui's studio example (Tidevann's workspace of pipelines, schemas and queries, the runs of its
pipelines and the tables its queries read, on a simulated backend), ported one to one as
`examples/studio`. Its manifest is `parity/studio.json`; the web's screens are shot into
`parity/studio/web/` by `bun scripts/parity.ts web studio`.

## Where it stands

- The data is the web's to the value (`model.rs`, `seed.rs`, `tables.rs`, `sql.rs`, `yaml.rs`,
  `pipeline.rs`, `pipeline_edit.rs`, `simulate.rs`, `backend.rs`, checked in `tests/web.rs`
  against the web's own modules run under bun): the workspace's files, three weeks of tables, the
  SQL engine its queries run on, pipelines read from their YAML and edited back into it, and runs
  simulated step by step with their logs.
- The frame: the rail's places over the workspace's tree (`RailBody::places_above`, new in the
  library; a place's empty count hidden, as the web's), each project's files by kind with a dot on
  one not saved (`TreeNode::dot`, new), and the tables with their rows; each row's menu (New in a
  project or a group; Open, Rename, Save, Move to, Delete on a file); a file renamed in place in
  its row (F2, a double-click or the menu's Rename; its extension kept, a name the workspace
  refuses said under the field), the projects, groups and tables keeping their names; a file
  dragged to another place in its group or into another project's; the trail with the file's
  name in the code face; Save all and New file; and the status line.
- The work area: the open files and tables as tabs with their menu, over the editor the tab names.
- A pipeline: its YAML checked against the pipeline schema with the `${...}` references left to
  the app (`CodeEditor::deferred`, new in the library), completed and described from the
  pipeline's own words, beside its steps on a graph that edits them (the graph add-on's
  `PipelineGraph` with its toolbar, picker, notices and undo), the chosen step's settings as a form
  drawn from the schema, the problems, and its last run's graph and log. Under the graph the step,
  the problems (counted) and the log (off until a run, its run's head over it, Open run at the
  strip's end) are the pane's tabs (`PaneTabs`, at the bottom, small). The step's settings are an
  inspector's rows: its id in a `PropertyRow` (a mono small `Input`, taken on Enter or leaving,
  put back by Escape, the reason it is refused under it) over `SchemaForm`'s inline layout. A step
  chosen on the graph scrolls the text to it; on the graph alone a problem chooses its step. Text,
  Both or Graph; Run and Cancel; the editor pops out into a window with the reference beside it
  (`WindowedPane`).
- A schema: checked against JSON Schema 2020-12 (`json_schema_2020_12`, new in the library, BSD 3),
  beside a value tried against it, with the problems of either.
- A query: SQL run over the tables with Run or Mod-Enter, its rows in a table under it, a refusal
  marked where it is; table and column names completed and described.
- A table: its columns and what each holds over its rows, searched (`SplitPane::down`, new).
- Runs and a run's page: every run newest first, searched; a run's state, its failure as a
  `Problem`, its steps live on a `RunGraph`, and its log with the failing step marked.
- The dialogs: a new file's kind, project and name; a delete; and closing tabs with
  changes not saved (`DialogShell::other`, new in the library: Save, Don't save, Cancel).
- Settings over the page (the editor's text and its aids, the look with the studio's carried
  themes, the workspace's tabs and the demo's data), the palette and the file switcher (Mod-P);
  Mod-Shift-S saves all. A key cap's modifier symbols draw as their icons (`⇧`, `⌥`, `⌃` beside
  `⌘`). A problem's kind in a list is a dot (`Cell::Dot`), and a list may leave out its head row
  (`DataTable::heads`), both new in the library.

## The web's screens

The web's screens in `parity/studio/web/` were shot again at sokkel-ui 13fa7c09, after its `Tree`
gave a row's menu button room only while it shows: a file's name keeps the row's whole width at
rest, as egui's has since the scene editor's port. The tree, the tabs, the trail, the settings and
the status line now match the web's to a pixel or two. A pane's head (`PaneHeader`) had stood 4
taller than the web's 36, its title's row held to egui's least height for something to press;
it is now `panel-head` tall, and the editors' text starts where the web's does. The empty runs
page's lines had fallen by the page's 24 gap; `Empty` now keeps its own gaps wherever it stands.

The example's changes up to sokkel-ui 13fa7c09 (#1000, #1001 and the renames before them) are
ported, and three screens cover them beside the web's: `studio_pipeline_step` (the validate step
chosen on the graph, its settings under it), `studio_rename` (the file renamed in its row to a name
its group has, refused) and `studio_pipeline_log` (a run ended, its graph and its log shown). The
manifest's steps may now type words (`type:words`). Bringing them level took the library with it:

- `SchemaForm` leads with the gap its issue marks' strip keeps on the web (16, 8 inline), and an
  inline form's number scrubs from its row's label, its figures tabular, as the web's small
  `NumberField`.
- An `Input` in the code face takes the text's own size (the web's input takes no mono share), and
  a placeholder is drawn in the input's face, never at a line height of its own that stood the
  field 2 taller than its text.
- `Input::id` names the text for a label to focus (`PropertyRow::label_for`), and `PropertyRow::hint`
  says what the property is on its name, as the web's label given a `title`.
- A `Tree` row's rename field stands in the row's own height: it had stood 4 taller, its text
  lower and the rows under it pushed down.

A table's cells now keep the web's 12 of padding at their start and their end whatever their
alignment (`px-3`), and its columns share the row as the web's grid tracks do, each track its
column's width and 12. A right-aligned figure had stood against the next column (`4,000` and
`send-digest` 13 apart where the web's are 24) and the columns had come out a little off (the `id`
column 10 narrower); the table's and the query's columns now stand where the web's do to a pixel
or two.

## Open

- The step's kind and the line under it stand 2 higher than the web's, and the settings' section
  with them: the code face's line in egui is a little shorter than the web's `text-sm` line.
- A step chosen on the graph scrolls the text so its line is seen, and marks it; the web centers
  it with only the caret there.
- A run's log stands 2 lower under its head than the web's, and its times differ by a few tens of
  milliseconds a step: the web's are measured on the browser's clock, its timers firing late,
  and egui's on the simulated one.
- A name being renamed in a tree row is drawn in the foreground ink; the web keeps the chosen
  row's primary ink in the field.
- The empty runs page's state stands 7 lower than the web's at its title and 12 at its button:
  the example centers it by its own reckoning, and its lines stand a little looser.

- One undo for the text and the graph: the graph's undo holds every change of the text, but the
  editor's own Mod-Z undoes its own typing only.
- A run's page header says its state in words; the web shows it as a chip in its meta line.
- A table's first column is not pinned with its rule as the web's table variant pins it, and a
  table's bar with no search stands about 6 taller than the web's.
- The tried value is kept as it is typed; the web keeps it half a second after typing stops.
