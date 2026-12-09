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

## Open

- The inspector's rows stand a few pixels taller than the web's, so the card ends about 13 lower.
- The context chip in the composer is edged where the web's is a wash alone, and the composer
  stands about 12 taller.
- The console's level column is wider than the web's.
- The dock's tabs are named for screen readers in capitals, as they are drawn
  (`tests/screens.rs` presses `PROJECT` and `CHAT`).
- A dragged asset can't be dropped on the reference field, and its list is searched by label
  alone.
- The schema form's `x-widget: slider` isn't drawn as a slider.
