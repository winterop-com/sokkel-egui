# Dataviz: sokkel-ui's dataviz example in egui

sokkel-ui's dataviz example (Tidevann's Visualizer: datasets imported from a file or pasted, charts
built from their columns with a live preview and views suggested for them, saved charts, boards of
charts filtered together and presented, and charts shared as links that carry their data), ported
one to one as `examples/dataviz`. Its manifest is `parity/dataviz.json`; the web's screens are shot
into `parity/dataviz/web/` by `bun scripts/parity.ts web dataviz`.

## Where it stands

- The data is the web's to the value (`model.rs`, `seed.rs`, `parse.rs`, `shape.rs`, `views.rs`,
  `share.rs`, `backend.rs` and each page's and dialog's words and logic in `visualizer.rs`,
  `chart_view.rs`, `dialogs.rs`, `import_dialog.rs`, `inputs.rs` and `pages/`, checked in
  `tests/web.rs` against the web's own modules run under bun). The figures are shaped with the
  charts add-on's data module (`sokkel_egui_charts::data`: cells, rows, the pivot, the quantile and
  the ways figures combine), which replaced the example's own copy (`chart_data.rs`); the regions
  are `examples/records/data/regions.json`, shared rather than copied. The backend gained
  `restore`, the rows eframe's storage keeps put back on a new visit.
- The frame (`app.rs`): the rail with Datasets, Charts and Boards over their descriptions and
  counts, the boards in the person's order, and Settings; the top bar's trail with its links and
  the palette's button; the status line with where the changes stand and the three counts. The
  address is the web's hash route: `datasets[/<id>]`, `build[/<id>]`, `charts[/<id>]`,
  `boards[/<id>[/present]]`, `shared/<payload>`, and `settings[/<section>]` over the page; anything
  else is a page that leads nowhere. The backend's answers come on the app's clock, 150 ms after
  each call, as the web's simulated latency; its toasts (with Undo and Open) and the places it goes
  to are followed each frame.
- The pages (`screens.rs`): the datasets as a searchable table with each one's columns, size,
  charts, source and age, New chart, Download CSV and Delete (asked first); a dataset with its
  title and description edited in place, More (Download CSV, Duplicate, Delete) and New chart, and
  the Rows, Columns and Charts tabs: rows searched, filtered, selected, edited in place by type,
  added, duplicated and deleted (their menu shown on hover); columns renamed, retyped, added and
  deleted (asked first); the charts drawn from it. The builder: Back, Download (data as CSV), Share
  and Add to board (held until the chart is saved), the live preview of the view in its frame, the
  note under it, the suggested views as cards with their charts drawn small, and the options
  (Chart, View, Columns, Figures, Look) in a split pane; the form bar with Discard, Save as new and
  Save. The saved charts as cards (the default) or a table, sorted by when they were saved. The
  boards in the person's order, dragged by their grips. A board with its title edited in place,
  Present, Edit (a draft kept by Done or thrown away by Cancel, charts dragged on from the
  palette), Add chart and More; its filter bar across every chart whose dataset has the column,
  kept with the board; its panels each drawn as their view with Edit chart, Download CSV, Edit the
  board and Remove from board (with Undo). A shared chart rebuilt from its link, kept here with
  Keep a copy.
- Each view is drawn as the web's `ChartView` (`draw.rs`): bar, line, area, scatter, pie and
  heatmap by the charts add-on's `ChartPanel` from the web's chart spec; the map as the regions
  shaded by a sequential scale with its legend (Less, More, No figure) and the picked region's
  popup; the figures as a table; one figure as a `StatPanel` with its course and change.
- Settings (`overlays.rs`): Charts (the palette with its swatches, how figures combine, suggested
  views), Numbers (format and decimals, with the sample written as set), Appearance with the
  carried themes, and the demo's data reset (asked first); each section's Reset to defaults. The
  dialogs: Import data (a file dropped on the window, or rows pasted, the columns' names and types
  editable before anything is kept), New board and Board details, Add a chart (its width and the
  saved chart), and Share with the link and Copy link. The palette: the page's own commands (This
  chart, or the board's), the places, the actions, every dataset, chart and board, and the look.
  Everything kept is saved with eframe's storage.
- New in the library: in the core, `ItemCard::icon`, `ItemCard::media` and `ItemCard::title_lines`;
  `DataTable::cards` (the rows as a grid of cards, with the bar's table and grid toggle,
  `TableState::grid`, the sort menu in the grid and a row's actions at its card's corner) and
  `DataTable::actions_on_hover`; a table's row actions standing before its chevron rather than over
  it; `Select::dot_rows` (a palette's swatches before each option); `PageHeader::edit_description`
  and the count beside an editable title; a primary button's trailing icon in its own ink. In the
  charts add-on, a value axis up the side of a chart under 140 tall takes two steps rather than
  five, as the web's `EChart` sets `splitNumber`.

Since the web's screens were shot again at sokkel-ui 13fa7c09 (the port was from c95b8911): the
builder's options and preview stand in the web's `EditPreview` (the preview flush, the options
padded and scrolled), and View is a `Segmented` with each view's icon and description, as the web's
builder now has them. A table's column takes the web's track less the 12 a cell's padding adds
(`cell`), so the rows' heads wrap within their columns as the web's; the suggested views stand
three across at the web's `min="sm"`; New chart and Present stand inline in their rows, and
the end column is the web's 92 (a chevron takes 1.5rem after a row's menu, in the library's
`DataTable`); a dataset's tab stands 8 under the tab list, as the web's `Tabs`. The
dataset's description sits muted under its title (`InlineEdit::ink`, new in the library). Download
has Chart as PNG and the shared page its PNG button: the chart's place on screen saved as a PNG
(`download_picture`, new in the library); the backend's CSV files are now written to Downloads,
where before they were made and dropped. Import takes a file from the system's dialog or dropped
on the window, in the web's field (`FileField`, its zone, limits and refusals, and
`AttachmentList` for the file taken, new in the library; the dialog by `rfd`). A board's map is
framed clear of its legend's corner and the controls' (the maps crate's fit pads the corners its
legend and controls hold, as the web's `fitCamera`). A board presented stands in a window over
everything, the app full screen (`WindowedPane::fullscreen`, new in the library). The dataset's
rows' selection bar has Delete N (`DataTable::bulk`). The table's pinned first and end columns
with their rules were already drawn by the core's `DataTable`.

## Open

- A chart's PNG is the chart as the screen draws it, at the screen's pixel density: the web's
  ECharts renders the chart a second time off screen, its title and legend drawn into it, at twice
  the density (`getDataURL({ pixelRatio: 2 })`); an egui app draws only its window's frame, so the
  picture is cut from that.
