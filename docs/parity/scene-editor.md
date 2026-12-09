# Scene editor: sokkel-ui's scene-editor example in egui

sokkel-ui's scene-editor example (Tidevann's 3D scene editor: the harbor's pier scene edited in a
viewport, its objects played by small Lua scripts, the panes docked around it, on a simulated
backend), ported one to one as `examples/scene-editor`. Its manifest is `parity/scene-editor.json`;
the web's screens are shot into `parity/scene-editor/web/` by `bun scripts/parity.ts web
scene-editor`, and `tests/screens.rs` draws the same five.

## Where it stands

- The data is the web's to the value (`model.rs`, `seed.rs`, `collections.rs`, `history.rs`,
  `play.rs`, `console.rs`, `assistant.rs`, `lua.rs`), checked in `tests/web.rs` against the web's
  own modules run under bun, with a held clock and a stand-in for React's hooks
  (`tests/web/react.ts`). It covers the seed, every prefab's shapes, the scene's objects, names and
  copies, and the console's stamps. It runs `useSceneHistory` with scene and script edits in one
  undo history (joins inside 1200 ms, the 200-step depth, the sources each step changes), and
  `usePlayer` with play, pause, step, stop and frames at each time scale, including failing and
  missing scripts. The assistant gets 69 prompts. The web's 49 Lua sources are each started and
  updated five times.
- Lua (`lua.rs`): the web's own small interpreter ported line for line, with no mlua and no C. Its
  numbers, texts and errors are JavaScript's, as `lua.ts` has them.
- The frame (`app.rs`):
  - no rail (`Shell::rail(false)`, new in the library);
  - the top bar with the mark, the trail, and Play/Pause, Step and Stop in its middle
    (`TopBar::center`, new), each shut with the web's reason (`IconButton::reason` and
    `IconButton::shortcut`, new);
  - the palette's button, Undo, Redo and Settings;
  - the status line: saved, the objects, the selection, the time played.
- The editor (`editor.rs`) on `DockLayout`: the hierarchy and the chat on the left, the inspector
  340 wide on the right, and the project and the console across the whole foot
  (`DockBottomSpan::Full`). The scene and the open scripts are document tabs, with the web's
  "Nothing open" once all are closed. The scene is saved 600 ms after it last changed. The keys
  are the web's: Mod-Z, Mod-Shift-Z, Mod-D, Delete, Mod-P (play or pause) and Mod-Shift-P (stop).
  A delete says so in a toast.
- The panes (`panels.rs`):
  - The hierarchy: a `Tree` with rename, hide (and show all from the scene's row), and Frame in
    view, Duplicate and Delete in each row's menu. A script's icon is drawn at the row's end
    (`TreeNode::meta_icon`, new).
  - The chat: the empty state, the turns, and the composer. The selection stands as the
    composer's context chip, which can be removed, with a note under it (`Composer::context` and
    `Composer::note`, new).
  - The project: an `AssetGrid` of the scene, the prefabs (a double-click adds one) and the
    scripts (a double-click opens one), with New script.
  - The console: a `LogView` edge to edge with its levels, folding and Clear.
  - The script editor: `CodeEditor` with Lua as a plugin language (`lua_language.rs`), its first
    problem marked on its line as it is typed.
  - The viewport: `SceneCanvas` with the tools, the axis gizmo, and the view bar for the space,
    snap, the grid and framing. While the scene plays, the handles are put away.
- The inspector (`inspector.rs`): the web's `THING_SCHEMA` in a `SchemaForm` laid out inline
  (`SchemaFormLayout::Inline`, new): the name, then the transform as three vectors, the look as a
  color and a switch, and the script as a `ReferenceField` (new) over the scripts. A half-typed
  vector or color leaves the object as it was. The card is as tall as its fields
  (`Inspector::fit`, new). While the scene plays, it says to stop first.
- Settings over the editor (`settings.rs`): editing (grid, move, rotate and scale snap), play (the
  time scale), the look with the carried themes, and the demo's data. The snap fields stand at the
  web's input's own size, their unit after it (`NumberField::own_width`, new), each within a
  pixel of the web's, the digits at the start. `Input` with a unit had kept the unit's room
  counted from past the text, so the frame grew by the text's width, and in a row laid from the
  end its text stood at the end; it now sets that room before the text and lays its content from
  the start wherever it stands.
- The palette: the scene's commands (play or pause, stop, undo, redo, new script, add each
  prefab, settings), the look, and the demo's data.

- Closed against the web's DOM (measured in the browser at sokkel-ui 13fa7c09):
  - The inspector's card ends where the web's does. Its rows were never taller: each
    `ComponentSection` put the item gap (4) between its header and its body, and drew its rule
    inside its bottom padding where the web's `border-b` stands under it; the `Inspector`'s code
    line was `interact_size` (32) tall where the web's is its copy button's `control-xs` (24), and
    its padding did not count the card's 1 wide edge. Every rule now falls on the web's row.
  - The composer is as tall as the web's: its context chips stood in a wrapped row as tall as
    `interact_size` (6 over and under each chip), and its controls' row was 2 taller than
    `control-sm`. The chip itself was already the web's info wash, edge and all (both transparent).
  - The console's level column is as wide as the widest level shown plus 12, as the web's table
    lets the text's `w-full` take the level cell's `w-14`; the time and source columns are sized by
    the lines shown, as the web's cells are.
  - The dock's tabs are named for screen readers in their titles' own case (`Project`, `Chat`);
    egui_dock names a tab by the text drawn, so `DockLayout` names it again.
  - `ReferenceField` takes a drop: an egui drag whose payload is a `DragData` (an `AssetGrid`
    tile's, which now carries the asset's own kind as `item_kind`) or one carried from the
    keyboard, of a kind it takes; while one is over it its edge is dashed in `primary` on the
    `accent` ground and it says `Drop to set {item}`. Its list holds every word typed, as the web's
    `filterLocal`, or is answered by the app's search (`ReferenceSearch`, as `loadOptions`, also
    through `SchemaForm::reference_search`), answered in one page, with Searching, a failure and
    Try again. The web's scene editor draws no `DragDrop`, so its inspector takes none either.
  - `SchemaForm` draws `x-widget: slider` on a number with both bounds as an editable inline
    `SliderField`, its step `multipleOf`, 1 for an integer, or a hundredth of the range. Its inline
    rows also carry their description on hover, a star when required, and an untitled key in mono
    (`PropertyRow::required`, `PropertyRow::mono`).

## Open

- Nothing of the scene editor's own. Text in egui stands a pixel or two lower in its line than
  the browser's (the faces' metrics), and the mono face runs a little wider, across every example.
