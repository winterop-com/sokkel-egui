# Cut: sokkel-ui's cut example in egui

sokkel-ui's cut example (Tidevann's video editor: projects cut from a bin of procedural clips,
with a preview, an inspector and a multi-track timeline, on a simulated backend), ported one to one
as `examples/cut`. Its manifest is `parity/cut.json`; the web's screens are shot into
`parity/cut/web/` by `bun scripts/parity.ts web cut`.

## Where it stands

- The data is the web's to the value (`model.rs`, `seed.rs`, `media.rs`, `sound.rs`, `render.rs`,
  `history.rs`, `playback.rs`, `export.rs`, `backend.rs`, `editor.rs`, checked in `tests/web.rs`
  against the web's own modules run under bun): the projects and their edits, every edit a pure
  function with undo and redo over it, the playhead at its rates, the clips' scenes and sound, and
  the export's frames and words.
- The frame (`app.rs`): the rail with Projects, the five projects edited last under Recent and
  Settings, collapsed to its icons while a project is open (`Shell::collapsed`); the trail; New
  project in the top bar; the status line with the projects counted, or the open edit's length.
- The projects (`projects_page.rs`): a `MediaGrid` of wide `MediaCard`s (the media add-on), each
  with its edit's still a second in, its length, its clips and when it was edited, and its menu
  (Open, Rename, Duplicate, Delete); the empty state.
- The editor (`editor_page.rs`): the header with Undo and Redo (shut with their reason), Rename,
  Duplicate, Delete and Export; under it the dock add-on's `DockLayout` as the web's `cut-editor`:
  the preview as its documents, the media on the left and the inspector on the right, 320 wide,
  and the timeline 360 tall across the bottom under all three (`DockBottomSpan::Full`), each pane
  headed by its tab with the panel's own buttons, its add, more and fold buttons. The edit is saved 600 ms after it last changed and once more as the editor
  closes. The keys are the web's: Space, J, K, L, the arrows (a second with Shift), Home and End,
  Mod-Z and Mod-Shift-Z, S, Delete and Backspace (Shift closes the gap), T, `=`, `-`, `0` and
  Escape; while the timeline has the focus the keys it answers itself are its own
  (`ClipTimelineResponse::focused`, new in the library).
- The bin (`bin_pane.rs`): the pictures under their stills and the sounds under their bars, each
  dragged onto a track of its kind (`DragData`), placed at the playhead when pressed or at the end
  of its track from its menu, or by the grip beside its title (`MediaCard::drag`, shown on hover
  or focus, which picks the card up from the keyboard too); the pane's Type button adds a title
  at the playhead.
- The preview (`preview.rs`): the edit's frame at the playhead painted straight from the scenes,
  its titles at weight 700 as the web's canvas font; the scrub bar, the timecode, the transport,
  the rate chip while J or L play faster, and the level.
- The inspector (`inspector.rs`): a panel section titled for what is chosen: the edit's summary; a
  clip's name and text, its start, in and out points and duration as an inspector's rows
  (`PropertyGroup`, `PropertyRow`) of bare timecode fields whose labels scrub them a frame a step
  (`NumberField::bare`, `scrub`, `format`, `parse` and `mono`), its volume as an inline slider
  with a number box, and what it is; several clips each with its start and length. Split and
  Delete stand in the pane's header while a clip is chosen. A time typed becomes the clip's as soon
  as it reads as one, as the web's `TypedField` takes it, the keystrokes one step of undo.
- The timeline: `ClipTimeline` with moves, trims, splits, deletes, the tracks' toggles, drops from
  the bin and snap; split, delete, ripple delete and the zoom in its pane's header.
- The dialogs (`dialogs.rs`): a new project's name, a rename, a delete; the export
  (`export_dialog.rs`) with the file's name, the resolution and what it would make.
- Settings over the page (`settings.rs`: playback, editing with the new title's length as a bare
  number field, `NumberField::bare` new in the library, the export's resolution, the look with
  the carried themes, the demo's data) and the palette (`palette.rs`).

## Open

These are limits of the engine, not differences of the port:

- No export is made: the web encodes the frames as VP8 and the mixed sound as Opus through the
  browser's WebCodecs and writes WebM, and egui has no video or sound encoder to hand them to.
  `export.rs` paints and counts every frame as the web does; the dialog says what it would write
  and Export stays shut with why.
- No sound plays: the web plays the clips through the browser's Web Audio, and an egui app has no
  audio output. The playhead's cues are let go; the level and mute are kept but change nothing heard.
- The light preview setting is kept and saved but draws the same: the web draws the frame into a
  canvas of a fixed 960 by 540 pixels (480 by 270 when light) that the browser scales to the pane,
  while egui paints the frame as shapes tessellated at the pane's own size each frame, with no
  canvas of a fixed pixel size to draw into and scale.
- The bin's lines under the titles keep a letter more than the web's ("A harbor town..." where the
  web writes "A harbor tow..."), though both cut a letter at a time in the same room: the line with its
  ellipsis comes out within a pixel of the room in egui's measure and just past it in the
  browser's, so egui keeps the letter the browser lets go.
