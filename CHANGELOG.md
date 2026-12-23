# Changelog

sokkel-egui follows semantic versioning before 1.0 as Cargo reads it, on one release train with
sokkel-design: its minor is the contract's, and a breaking change moves the whole train to the next
minor; anything else raises the patch. Each release's tag names the sokkel-design commit it draws.
Consumers take a release by its tag:

```toml
sokkel-egui = { git = "https://github.com/winterop-com/sokkel-egui", tag = "v0.46.0" }
```

## Unreleased

- A lone point, a figure on a line with none before or after it, is a dot 5 across in every kind
  that draws a line, linked charts and `TimeSeriesPanel` among them, as sokkel-design's
  `lonePoint`: a series with one figure no longer looks empty. Story Charts/Dashboard panels/Lone
  points.
- The arcs of the gauge and rings kinds have smooth edges; they were drawn as a bare mesh,
  which egui does not smooth.
- `GaugePanel` draws the chart's gauge kind (`ChartKind::Gauge`), so a dashboard's gauges match
  the charts': the track in the grid's color, the figure at `chart-stat-size` (small and the body
  112 on a phone), the dash for no reading, one band in the dial's color without thresholds;
  `label`, `format` and the frame's options; one image node named by its title. A grid lays it
  with `GridCells::gauge` (an arranged one where `ArrangeItem::paired` says so) and it takes half
  the row under 672 (`PanelSpan::paired_columns`).
- `HeatmapPanel` draws the chart's heatmap kind (`ChartKind::Heatmap`): its oklab ramp, the hover
  edge and tooltip, figures for one pair summed; `first_row` (`FirstRow::Top`), `label_every`
  (also `ChartSpec::label_every`), `show_scale`, `format`, `figure`, the frame's options and its
  data view (`data`, `default_data`, `view`). The analytics example's retention heatmap puts its
  first cohort at the top, as the web's.
- `DashboardRow`, after sokkel-ui's: a collapsible group of a dashboard's panels under a heading.
  Its head 28 tall is the toggle (a 16 chevron in `muted-foreground` turning a quarter to point at
  the title while collapsed, the title in `text.sm` at medium weight cut short first, and while
  collapsed the count from `DashboardRowWords`, `dashboardRow.panels` in the catalog), a 1 tall
  rule in `border` and the app's `actions`; 6 under it the panels in a `DashboardGrid` of their own,
  `dense` by default. Open held by the row from `default_open`, or by the app with `open`; Enter or
  Space on the focused toggle (its outline in `ring`, no offset) opens or collapses it, and
  AccessKit hears it expanded or collapsed. Story Charts/Dashboard/Rows.
- `VariablesBar`, after sokkel-ui's: a dashboard's variables (`Variable::select`,
  `Variable::toggle`) as the chips `variable_select` and `variable_toggle` draw, 6 apart and
  wrapping, and `end`'s controls at the end of the last line, 6 apart, on a line of their own
  where they do not fit after the last chip. A chip is at least a finger tall on a phone. The
  metrics and analytics examples draw their bars with it, 28 tall
  as the web's (32 before), the chips centered on a line the end makes taller. Story Charts/Dashboard/Variables bar.

- `ProgressCell`, after sokkel-ui's: how far a thing with counted steps has come in a table's
  cell, a 4 tall track and the count `done/total` in the code face, partial in primary (or good
  with `ProgressCellTone::Good`), done in good, failed in critical, the count faint with nothing
  done, faded when quiet; a progress indicator named by `progressRing.label` and said by
  `downloadButton.progress`. `Cell::Progress` puts one in a `DataTable`, sorted by the share done
  (`progress_share`), and `progress_count_chars` lines a column's bars up.
- `RefreshControl::refreshing` turns the refresh arrow while a refresh runs, and the interval is
  written by `RefreshWords::seconds` and `minutes`, read from the catalog's `refresh.seconds` with
  the rest of `refresh.*` (`RefreshWords::from_catalog`). The metrics example's refresh takes
  400 ms, the arrow turning and the panels loading, as the web's.
- `BarGauge` takes the frame's options (subtitle, info, actions with `show_with`, loading, empty,
  stale and `stale_since`, failed or error with technical and Retry answered by `show_response`,
  words), `mode` (`BarGaugeMode::Basic` fills each bar flat) and `format`; the gradient bar keeps
  the track's corners, the figure is in the code face at `text.xs` with tabular figures, a missing
  reading is the dash (U+2014), and each track is an AccessKit meter named by its reading with
  its min, max and value.
### Drift closed (dashboard A4): sub nav, dashboard arrange, time range picker

- `SubNav` takes `title` (a group label, the column's name), `label`, `actions` at the top row's
  end, `from` (`SubNavFrom`, lg by default: below it the column is not drawn), `open` (a drag well
  past the narrowest fades the column and a release folds it, as does ArrowLeft at the narrowest;
  the folded edge opens it again with Enter, Space or ArrowRight, each said in a live region, the
  width eased over `motion-base`), `range`, `default_size`, `resizable` and `SubNavWords`. Its
  edge draws the 2 wide primary line while hovered, focused or dragged, steps 16 with the arrows,
  goes to the ends with Home and End, and puts back the default with Enter or a double press.
  `show_content` draws it without a search; `show` answers `SubNavResponse`.
- `DashboardArrange`: Enter or Space on a grip picks its panel up, the arrows aim it with the
  landing line showing where, and Enter or Space puts it down; Space on a palette widget carries it
  onto the grid, Enter alone adds it at the end; Escape puts back what is carried. A keyboard move
  is said (`DashboardArrangeWords::moved`) and the palette is named (`palette`).
- `TimeRangePicker` takes `RangePreset`s (`with_presets`, `RangePreset::defaults` named by the
  words' `last_hours` and `last_days`, relative `days` or absolute `between`), `today`, `min`, `max`
  and `max_days` (a preset reaching outside them turned off, the calendar's days outside them shut,
  the longest span beside the heading, Apply waiting for a span that keeps to them), `times` with
  `clock` (two time fields under the calendar, the trigger writing the times, `range_label_at`),
  `open`, and `TimeRangeWords` with `start`, `end`, `between`, `last_hours`, `last_days` and
  `longest` from the catalog. `RangeCalendar::limits` shuts days (`range_day_shut`).
- The dhis2, records and metrics examples use them: the columns named Hierarchy at the web's widths,
  the program rules column's title and New action, and the metrics range with its times.
### Drift closed (batch B): fields and small parts

- `Checkbox` takes sokkel-ui's `CheckboxField` options: `description` (a line under the label in
  `text.xs`, `muted-foreground`), `tone(CheckboxTone::Critical)` (the row on `critical/4` with a
  `critical/30` edge, 12 by 10 in, no hover wash), `dot(KindColor)` (a 10 dot before the label's
  first line, 8 before its words), `quiet(CheckboxQuiet::Unchecked | Checked)`, and `reason` (shut
  yet a Tab stop, the row faded, the reason in a tooltip on hover, focus and a tap and as the box's
  description). A disabled row fades once, the box with it. A box's hit area reaches 12 past it
  across and 8 down and up. `checkbox_list` sets its fields 2 apart.
- `SwitchField` takes `note` (a word after the label in `text.xs`, faint) and `reason` (the switch
  disabled, the reason under the label in place of the help mark, and the switch's description);
  its help mark is a button and a Tab stop named by its words, the tooltip on hover and on focus; a
  long label breaks within the room the switch leaves, the note and the mark wrapping under it; a
  disabled field keeps its label's ink. `Switch` is said as a switch (`Role::Switch`) and its hit
  area reaches 12 past it across and 8 down and up.
- `LineItems` draws its labels, sums and total in the ink of what holds it, as a money sum does.
- `Markdown::link_label` gives the words a `[[link]]` with no label of its own shows (the web's
  `links.label`), a framed embed's link too; a press still gets the target.
- `Rail::ribbon`: a press that is on wears the place's paints and no place is marked, as the web's
  `ribbon`; the place shown is still said selected.

## 0.46.0 (2026-12-19)

- The core builds for the web again: a file dropped on a page is read in the background, as the
  browser hands its bytes over, and taken by a `FileField` or a `Composer` with its bytes and no
  path. `PickedFile::from_bytes` makes such a file; `PickedFile::from_dropped` is native only.
  `make wasm-check`, run by `make all` and by CI, checks the library crates for
  `wasm32-unknown-unknown` (all but `sokkel-egui-maps`, whose OpenFreeMap lookup is a blocking
  request).

### Drift closed (area B): a menu trigger's finger

- Every dropdown-menu trigger a part draws itself takes a finger square centered on it below 768,
  as the web's `FINGER_HIT`, and keeps its drawn size: the board card's, the item card's and the
  stat panel's menus, the table's card, list and row actions, the tree's and the rail's actions,
  the reaction bar's add button and the video player's quality. `finger_hit` senses a trigger that
  way and is public, so an app's own trigger takes one as the library's do. A dropdown menu stands
  by its trigger as drawn rather than by a wider hit area (an `xs` button's on a phone included).

## 0.45.0 (2026-12-19)

### Breaking

What an app must change to build against this release, each from a change listed below:

- A `TableWords` written as a struct literal needs the new `unsorted`, `ascending` and
  `descending` fields, or `..TableWords::default()`.
- A `PlaybackTimelineWords` written as a struct literal needs the new `months` and `day` fields, or
  `..PlaybackTimelineWords::default()`.
- A `Camera` written as a struct literal needs the new `poster` field, or `..Camera::default()`.
- `sokkel-egui-maps`: a `LayerFrame` written as a struct literal needs the new `labels` field.
- `sokkel-egui-charts`: a `ChartSpec` or a `ChartAxis` written as a struct literal needs the new
  `min_step` field, or `..Default::default()`.
- A `PaletteWords` written as a struct literal needs the new `failed`, `retry` and `see_all`
  fields, or `..PaletteWords::default()`; a `PaletteOutcome` one the new `retry` and `see_all`.
- A `DateFieldResponse` written as a struct literal needs the new `entered` field, or
  `..DateFieldResponse::default()`.

### Tables and lists

- `ChipTone::Status` reads sokkel-design's status chip paints (`chip.status-pending` and the other
  run colors' variants, the tones' own for good, critical, warning, info and neutral) instead of
  mixing the status token at 15 percent; a state no map knows wears neutral's. Skipped is a dashed
  edge with no wash, as the web's `StatusChip` draws it; a run state toggled on is edged in its ink.
  The resolved tokens are sokkel-design's at 43d785d.
- A table's sort menu is the web's `SortChoices`: its title, As given and each column that sorts
  as radio rows, then, while one sorts, Ascending and Descending as radio rows after a separator,
  192 wide and lined up with the button's end (`TableWords::unsorted`, `ascending`,
  `descending`). A column sorts by its words as the web's collator does: without case, a run of
  figures by its value ("Contact 9" before "Contact 14").
- `DataTable::total` gives the bar's count when the rows given are not all there are, as the web's
  `total`; the track roster counts its filtered tracks before the search while a filter is set.
- A table's rows as tall as their cells (`auto_rows`) are measured and drawn again in the same
  frame, so a new row no longer settles a frame late.
- The shortcuts dialog lists the keys parts bind while drawn, as the web's shortcut registry:
  `offer_bindings` offers them each frame and `offered_bindings` reads them; `ShortcutsDialog`
  lists them after the bindings given.
- A departure board's row says a late departure's planned time then its new one and the track by
  its number alone, as the web's row reads; its line's badge shows the line's name on hover; the
  mark's ground falls back to `warning-ink`.
- A line badge's hue is drawn on the contract's grounds: `chart-N-badge` and `kind-<hue>-ink`.
- A track card is washed while the pointer is anywhere over it, its affiliation chip included.

### Messaging, media and walls

- The call bar's controls wrap into rows 8 apart, each centered, only where even the narrow room
  cannot hold them in one. Its bound keys are listed in the shortcuts dialog under
  `words.shortcut_group` and said to a screen reader as `aria-keyshortcuts` names them. The moved
  device lists' submenus and the reactions' full list are cornered as the open bar is
  (`ReactionBar::picker_corners`, `EmojiPickerPopover::corners`).
- The call bar's tray gives its first reaction the focus as it opens, however it was opened, as
  the web's does: by a press too, where it used to leave the focus where it was. The reaction bar
  draws its focus ring only under keyboard focus (`focus_visible`), so a tray opened by a press
  shows none.
- The call stage keeps its bar's height under the last row in the same frame the bar grows.
- `Camera::poster`: an asleep camera shows its poster, an image's uri, contained in its tile at 60
  percent in place of what its feed draws.
- `PlaybackTimeline::zone` reads a `Zone`'s clock, following a change of its offset inside the
  axis as the web's `timeZone` does; `PlaybackTimelineWords::months` and `day` write a day in the
  app's language and order.

### Add-ons

- `sokkel-egui-maps`: overlay labels keep clear of those of a lower rank through the map's
  `LabelRegistry` (`LabelRank`, `LayerFrame::labels`), as the web's: a zone's name gives way to a
  track's, a link's measure to both. A track layer's cluster is on `foreground` mixed 86 percent
  into `card`, and a new track does not ripple while the window is minimized or covered
  (`LayerFrame::hidden`).
- `sokkel-egui-scene`: the axis gizmo's letters are in `on-fill`.
- `sokkel-egui-charts`: `ChartSpec::min_step`, the least step between the value axis' ticks and
  grid lines (sokkel-design's chart `minStep`), so counts from 0 to 1 with a least step of 1 tick at
  0 and 1, never at 0.2 and 0.4: on bars and lines upright and lying down, a scatter's y axis, the
  box plot, waterfall, bullet, range and fan, and linked panels sharing one scale. A two-axis
  chart's `ChartAxis::min_step` each takes its own, the spec's where it sets none, the right axis
  lined up with the left keeping its step. `LineChart::min_step` and `BarChart::min_step` on the
  panels' charts. `TimeSeriesPanel::decimals` also sets the value axis' least step to one step of
  the last place written (`min_step_of`: 1 for 0 places, 0.1 for 1), so a panel of counts ticks at
  whole figures (sokkel-design's time-series-panel `decimals`).

### Drift closed (area B)

- `PageHeader`: the back button is IconButton at sm, `control-sm` square at every density and a
  finger square on a phone, its corners at most 12; the chips and the meta stand 6 under what is
  over them (`layout.metaTop`) and wrap, 4 between their lines (`layout.metaRowGap`).
- `Kiosk` without a `label` is no named region, as the web's `section` without a name; with one it
  is a region named by it.
- `Segmented::option_width(SegmentedOptionWidth::Content)`, the web's `optionWidth="content"`:
  each option as wide as its own label with the same padding around every label, growing by the
  same amount with fill or where the options wrap.
- `StatusTile::detail_lines`, the web's `detailLines`: the detail takes that many lines before it
  is cut with an ellipsis, the row as tall as its tallest tile.
- `Freshness::locale` and `Freshness::zone`, the web's `locale` and `timeZone`: the tooltip's time
  is written in the app's locale (`install_locale`) or the one given, on the zone's wall clock
  (UTC without one), as `Intl.DateTimeFormat`'s medium forms for the locales the library knows
  (`freshness_time_in`).
- `BoardItemPanel`'s description wraps as `text-pretty` does: a last line of one word takes the
  word before it down. `Progress` shows no tooltip of its percent on hover, as the web's bar; its
  name and percent are still said.
- `MessageComposer`'s empty Send and its chevron are in `muted-foreground`, not `faint`.
- `RepeatField`'s weekday toggles are a group named by On for a screen reader; a field turned off
  by the `Ui` it stands in (a disabled `RepeatField`, a shut date or time field) stands on the
  disabled ground (`input/50`, `input/80` in dark), as a disabled `Input` does.
- `DescriptionList` is said as a description list: each term and each value it draws a node of its
  own, so a screen reader reaches a `TaskCard`'s facts; no picture moves.

### Drift closed (area B): filters and the rail

- `FilterBar`'s menu of fields and a set's values always hold their search, as the web's
  `OptionList` does, the values ticked when it opens leading it; a chip removed by its keys gives
  the focus to the next chip's face, or to Add after the last.
- `FilterChip::order(FilterChipOrder::Picked)`, the web's `order="picked"`: the values kept in the
  order they were ticked, said in that order; `FilterChip::option_row`, the web's option `row`:
  the app draws a row in place of its icon and label.
- `Rail::expanded`, the web's `expanded` and `onExpandedChange`: the parents unfolded held by the
  app, a change written back; `Rail::home`, the web's `markHref`: the head's mark and name are one
  link home, said by the rail's name (the name alone where the mark folds the rail), a press
  setting the flag the app passes.
- `FilterBar`'s editor draws a date's value, and a between's From and To, with `DateField` and its
  calendar, as the web's date input offers one: the filter's text read as a day and written back
  as `YYYY-MM-DD`, Alt and the down arrow opening the calendar, Enter in the field closing the
  editor, a day picked leaving it open. `FilterBar::today` gives the calendar's today (the system
  clock's by default). `DateField::bare` draws the frame alone, its label said to a screen reader
  only and its issue edging it; `DateField::focus` takes the focus on a frame; the response's
  `entered` says Enter was pressed as the input was left.

### Drift closed (area B): the command palette

- `PaletteSearch::see_all`, the web's `onSeeAll`: the list ends in a row to the full results page
  for the query, standing at the list's foot, taken by a press or Enter as `PaletteOutcome::see_all`.
- `PaletteSearch::failed`: a failed search lists no result and says so (`PaletteWords::failed`) over
  a Retry row, which comes back as `PaletteOutcome::retry`; the palette never says no command
  matches while the search fails or shows its wait.
- `PaletteSearch::debounce`, the web's `debounce` (150 by default): the first query is asked at
  once, a changed one once typing has paused; until then the earlier results stay, out of reach,
  dimmed and passed over past `wait-shown`, and Searching (with its spinner) is said under the
  commands where no result is listed. The commands stay within reach while the search is out.
- A search's results mark the query's words in their title and second line, as `Search` does.

### Drift closed (area B): the system's reduced motion

- `Motion::System` follows the system's reduced-motion setting, as the web's
  `prefers-reduced-motion` does: macOS's `accessibilityDisplayShouldReduceMotion`, Windows' client
  area animations, GNOME's `enable-animations` (through `gsettings`, best effort) and the browser's
  media query on wasm. `install` reads it where it sets egui's animation time, when first
  installed and at most every five seconds after, so every part that holds still with motion off
  (the alert ticker's slide and pulse among them) holds still when the system asks for less.
  `set_system_reduced_motion` pins it (for tests, or an app that reads it itself),
  `refresh_system_motion` reads it again at the next install, `system_reduced_motion` says what was
  read. New dependencies, each only on its platform and the version eframe already carries:
  `objc2-app-kit` (macOS), `windows-sys` (Windows), `web-sys` (wasm).

## 0.44.0 (2026-12-18)

### Breaking

What an app must change to build against this release, each from a change listed below:

- An exhaustive `match` on `MenuItem` needs an arm for the new `MenuItem::InsetLabel`, the label
  `MenuItem::label(..).inset(true)` makes.
- An exhaustive `match` on `SchemaIssueKind` needs an arm for the new
  `SchemaIssueKind::Unchecked { reason }`, the issue a schema form raises for a value it cannot
  check.
- An exhaustive `match` on `StackPlace` needs an arm for the new `StackPlace::End`; standing second,
  it moves the numbers of `Line`, `Secondary`, `Primary` and `None` up by one where a `StackPlace`
  is cast to an integer.
- A `BoardCardWords` written as a struct literal needs the new `due` and `due_title` fields, or
  `..BoardCardWords::default()`. Holding closures, it is no longer `UnwindSafe` or
  `RefUnwindSafe`.
- A `ShellWords` written as a struct literal needs the new `places` field, or
  `..ShellWords::default()`.
- `sokkel-egui-charts`: a `PanelWords` written as a struct literal needs the new `failed`, `retry`,
  `stale`, `loading`, `data`, `chart`, `category`, `series` and `value` fields, or
  `..PanelWords::default()`; a `ChartSpec` written whole without `..ChartSpec::default()` needs the
  new `label` field.
- `TextField` is no longer `Send` or `Sync`, since `TextField::note_ui` holds a closure.
- A `Column` written as a struct literal needs the new `stack_title` field, or is made with
  `Column::new`.

### Frame

- A strip's places (`Rail::strip`, with labels) scroll under its head as the nav rail's do, its
  foot's items staying under them.
- A frame with no foot, as sokkel-design's shell has it: `Shell::foot(false)` says the app gives
  no status line, so there is no strip and no foot row; the rail's foot cell (the account) stands
  at the rail's own foot, the page (or the bottom strip) reaches the window's bottom edge, and
  `ShellPart::Foot` is not asked for. Each part is drawn under an id of its own, so the page keeps
  its place as the foot comes and goes.
- `Shell::rail_mode` takes the web's `railMode`: `RailMode::Hidden` leaves the rail out of the
  frame at every width, a menu button at the top bar's start opening it as the drawer, and
  `RailMode::Collapsed` narrows it to its icons until its mark widens it for the reader, again
  narrowed once the mode comes back; `RailMode::None` is `Shell::rail(false)`.
- `Shell::phone_nav(PhoneNav::Tabs)` stands the rail's first places that have an icon
  (`Shell::phone_tabs`, four by default) as a tab bar along a phone's foot, under the status line
  and the panel's strip: each its icon in a 48 by 28 tile over its label, the place shown on
  `sidebar-accent`, a count or the unread dot at the icon's corner, the bar named by
  `ShellWords::places` ("Places"). The rail drawn in `ShellPart::Rail` hands the shell its places,
  so the app names them once, and takes the tab pressed: its place, or a press handed to
  `Rail::presses`. The whole rail, the account with it, stays in the drawer.
- A rail's places taller than the window scroll under its head, as the web's list does: the head
  stays, a strip's foot stays under them, and over a body they take at most half the rail.

- The rail lists an app's own things, as sokkel-design's parts/rail gives its four options: a
  group's `RailTitleStyle::Sentence` sets its title as written at the label's size, 20 from the
  rail's start; a parent's `RailEntry::open_icon` stands in its icon's place while it is unfolded,
  with no chevron, and on a parent with a page of its own it is the fold button (28 square, 6 from
  the row's start, named by the label with its expanded state); `Rail::actions` gives an entry a
  menu (`MenuItem`s, as the tree's rows take them) from a more button at the row's end, a ghost
  `xs` square seen while the row is pointed at, holds the focus or its menu is open, and a Tab stop
  after the entry named `words.actions` ("Actions for {item}"), the row's count or dot hidden and
  its words faded under it, Enter, Space or ArrowDown opening it on its first item and Escape giving
  the focus back, and the same menu on a secondary click on the row, the item chosen landing as a
  `RailAction`; and `RailActiveStyle::Wash` marks the place shown on its wash alone, no bar, every
  corner `radius-md`, in the flyout too.
- `RailEntry::page(false)` makes a parent a folder alone, folded by a press anywhere on its row, as
  the web's parent without an `href`; `RailEntry::text` an entry with no mark, its label at the
  row's start, collapsed its initial in the icon's place.
- In the expanded rail ArrowRight unfolds the focused parent and ArrowLeft folds it, from its row,
  its chevron or fold button, or its more button; from one of its entries ArrowLeft folds it and
  gives its row the focus, as the web's `RailParent`. egui moves the focus by neither arrow there.
- Storybook: Patterns/Rail's Sentence titles, Open icons, Entry menus, Active wash, and a chat
  app's sidebar putting the four together.
- A tree row's words fading under its menu's button are drawn again: the faded glyphs kept their
  places in the font atlas in texels, where a mesh takes them over the atlas's size.

### Pages

- `Section` is a region labelled by its heading, boxed or flat, as sokkel-design's parts/section
  has it: a screen reader hears the region named by the title, the title a heading at level 2,
  and the section's controls inside the region. `Section::heading_id` names the heading's id, as
  the web's `headingId`, for something else to point at. No picture moves.
- `Section` compared side by side with sokkel-ui's: Storybook's Patterns/Sections/Critical is
  the web's story of that path (a critical box with its meta, Retry and a description list, over
  a run on the graph's dot grid, flush), drawn at the web's 912 in light and dark. The heads, the
  critical rule and mark, the paddings and the dot grid match; nothing in the section moved.

### Overlays

- `Dialog::initial_focus` and `DialogShell::initial_focus` give the focus on opening to one of
  the app's own controls, by the id it is drawn with, as the web's `initialFocus` given a ref, in
  place of the body's first control (or the confirm, which it goes before).
- A dropdown menu's label is stepped in 28 on its own, as the web's label `inset`:
  `MenuItem::label(..).inset(true)` makes a `MenuItem::InsetLabel`, its words level with inset
  rows' and icon rows' in a menu holding no check. `MenuItem::Label` steps in only while the menu
  holds a check or radio row, as before. Storybook: Primitives/Menus/Dropdown menu/Inset.

### Fields and forms

- `OneTimeCodeField`: a paste leaves out the separators a code is written with, any space, the
  hyphen, the dashes U+2010 to U+2015 and the minus sign (`code_from_paste`, as the web's
  `codeFromPaste`), so a code pasted as 123-456 fills the places; `required_mark` draws the required
  word after the label in place of the star.
- `Field::note_ui` and `TextField::note_ui`: a part beside the label after the hint, as the web's
  `note` given a node (a badge, a link to the docs), 8 after the label on its line or under it where
  the line has no room, its text in the help's type and the muted ink; `TextField::note` takes the
  note's words, as `Field::note` does. Storybook: Primitives/Inputs/Text field notes.
- `SortableRow`, and `RepeatedGroup::grip` on it: a copy of the dragged item follows the pointer, a
  card the item's size with its name in a chip, as the web's drag overlay; a finger lifts an item
  only after holding its grip still 300 ms within 8, so a swipe lifts nothing; Space or Enter on a
  focused grip picks the item up to carry with the arrows and puts it down, Escape putting it back
  where it was picked up.
- `SchemaForm` fails closed on a pattern its checker cannot read (a look-around or a
  back-reference), or one whose test runs out of steps: the value is left unchecked, one critical
  issue at the root said in the banner over the fields ("The values cannot be checked, so the form
  cannot be sent", the pattern and why as its detail), and `blocking` holds, where the value used to
  pass as if it matched (`SchemaIssueKind::Unchecked`). The code editor's schema check says such a
  pattern with its `issue_unchecked` word. A banner's issue says its detail on a line of its own
  under it, as the web's. Storybook: Patterns/Schema form/Unchecked.

### Data

- `CodeEditor`: a JSON or YAML document naming the JSON Schema 2020-12 dialect
  (`https://json-schema.org/draft/2020-12/schema`) is checked against the dialect's meta-schema
  where the app's `resolve_schema` answers `Unknown`, or where the app gives no resolver, as the
  web's editor does; the meta-schema is the contract's `vendor/json-schema-2020-12.json`, which
  `make tokens` now copies in beside the resolved tokens (`crates/core/tokens/`) and
  `make tokens-check` holds to sokkel-design's.
- `BoardColumn`: the column is as tall as its cards up to the room it is given, and past it its
  zone scrolls on its own (the wheel or the scroll bar), so no card is cut at the column's foot; a
  card dragged near the zone's top or foot scrolls it that way, and a card carried from the keyboard
  scrolls it to the place it would land.
- `BoardCard`: the due date says the card's `due` and `dueTitle` words (`BoardCardWords::due`,
  `due_title`, read from the catalog's `boardCard.due` and `boardCard.dueTitle`), not `DueText`'s
  own. `DueText::text` and `title` set its words; `words::select_form` and `words::fill_date` read
  an ICU select and a date by its skeleton.
- `Board` says each step of a carry to a screen reader in a polite live region, as the web's drag
  engine does, with the catalog's `dragDrop.*` words (`BoardDragWords`, `Board::drag_words`): picked
  up, over another column or cell (named by its column's title, or `BoardZone::label`), at a place
  among its own column's cards or among the columns, dropped there, put back, cancelled.
- `Markdown` holds a text to what the app allows, as sokkel-design's parts/markdown-view gives its
  options: `link_schemes` lists the schemes a link may have to be live (`relative` for a path, a
  query or a fragment), any other link drawn as its words, and `javascript:`, `vbscript:` and
  `data:` never; `resolve_url` rewrites each link's and image's address first (`MarkdownUrlUse`), an
  image taking a `blob:` or `data:image/` address only from it; `heading_offset` moves every heading
  down, to h6 at most, an h5 or h6 set in the body's text; `inline_code` draws code in a sentence on
  a chip (the default), as the face alone, or on a `secondary` wash, bare in a table's cell.
- `Markdown::parts` draws the app's own parts by ID where the text has `<!-- part:ID -->`
  (`part_marker` for another word): a marker on a line of its own between blank lines is a block of
  its own, 12 above and below at the full width; one in a sentence is drawn under its block
  (proposal f92); a marker whose ID the app lacks draws nothing.
- `Markdown::streaming` and `caret`: while streaming, a 6 by 16 caret in the foreground 2 after the
  last words of the last paragraph, list item, table cell or code line, pulsing unless motion is off.
- `Markdown::allow_html` reads raw HTML outside code: a script's or style's content is dropped, the
  elements markdown has a look for drawn as it draws them and every other element as its words
  (proposal f93); off, HTML is shown as typed, as before.
- `Markdown::tree` draws a text already read into sokkel-design's markdown tree, in place of the
  text: its callouts, links between notes, embeds, tags, highlights and parts as the app allows, a
  text node's marks left as words, its `yaml` the frontmatter, and its nodes' `position` the lines
  `line` opens at.
- A mermaid fence is drawn as its source in a code block with its copy (proposal f91).
- `Markdown::allow_html` draws in markdown's own looks every element markdown has one for, as
  sokkel-design's decision 13 settles proposal f93: `br` a line break, `blockquote` a quote, `pre`
  a code block (its `lang` the fence's language), `table` a table (its first row the head, a cell's
  `align` its column's, a caption a paragraph above), an `input` checkbox a task's box and `mark`
  highlighted. A block element's words are a block of their own wherever its tags stand, so
  `<p>a</p><p>b</p>` on one line is two paragraphs; each block keeps the line it was written on.
- `Markdown` draws markdown's hard break, two spaces or a backslash ending a line, and a tree's
  `break`, as a new line of the sentence rather than a space.
- `Markdown::frontmatter_mode` takes the web's three: `MarkdownFrontmatter::Hide` (the default),
  `Show` (as `frontmatter(true)`) and `Markdown`, which reads the block as CommonMark does, a rule
  and a heading.
- `Markdown` reads math as the contract's allowance for a renderer without TeX has it (proposal
  f62): `$...$` as Pandoc reads a `$` (so prices stay prices), `$$...$$` and `\(...\)` in a
  sentence drawn as their source in the code face, and `$$` or `\[` blocks and `math` fences on
  lines of their own as a code block without a copy; `Markdown::math(false)` makes every `$` a
  dollar. A link's address closes past balanced parentheses.

### Tables and lists

- A stacked row's lead stands at its own height, at least the title's line: a name over its code
  or two lines of words keep both their lines. On a labeled card the title's line grows to the
  tallest lead and the title, the box, the grip and the menu stand on its middle, the card as tall
  as its values take; in the compact layout the lead stands from the line's top and the row grows
  when it is taller than the title and its facts.
- `StackPlace::End` puts a column at the end of a stacked row's title line, before its menu, such
  as a state or an amount: each value as wide as it is, 8 apart, together at most half the line,
  the title giving way 8 before them. The title is now the first column that is neither a lead nor
  an end value.
- A stacked card's line puts its value 12 after the column of names, not 8.
- A stacked title may be free, as the web's `stackTitle: 'free'`: `Column::stack_title` with
  `StackTitle::Free` draws the title's cell as it is, as tall as it needs (words wrapped, a name
  over its code never cut, or the app's own slot), 2 over and under it, the card or compact row
  growing with it; the box, the grip, the tree's control, the end values and the menu stand at
  the top of its line, and the leads from its top. `StackTitle::Line`, the default, keeps the
  title to one line as before.
- A `Cell::Slot` the app draws (`DataTable::slot`) is drawn in stacked rows and cards too: as a
  lead (a cover) at the size it draws, at most its column's width and at least the title's line,
  the line growing to hold it; as the title; and as an end value, as wide as it draws. Each is
  measured as it draws and laid out by that size from the next frame. Storybook: Patterns/Data
  table stacked free title.
- An empty table (no rows, neither loading nor failed) whose bar would hold only the Columns button
  draws no bar, as the web's: `DataTable::bar(true)` is the web's bar by default, and the new
  `DataTable::keep_bar` keeps it over an empty table too, as the web's `bar` set to true.

### Messaging, media and walls

- `Kiosk`'s foot stays in sight, as sokkel-design's kiosk now has it: in a room too short for the
  frame it is held at the frame's bottom on the frame's ground, over the gap before it and the
  padding under it, while the rest scrolls behind it; where everything fits it stands where it
  would anyway, so nothing moves.
- `CameraControl` takes the spec's keys: two arrows held together on the pad move the camera
  diagonally, the pad being one stop with its direction buttons out of the Tab order; Home on the
  pad sends the camera home; Enter or Space held on a zoom button zooms until released. The presets
  are a group named by `words.presets`, each pressed one marked.
- `DetectionTimeline`'s playhead is a slider, the first stop, named `words.position` ("Time shown"),
  its value the time: the arrows move it by `step` (a second by default), Shift by a tick, PageUp and
  PageDown by ten steps, Home and End to the ends.
- `PictureZones`: the zones' names are a list of one Tab stop, the arrows, Home and End moving along
  it and Enter or Space picking; while drawing, the arrows move a cursor ringed in the picture (Shift
  by five times as far), Enter places a point at it, or finishes on the last point, and Escape
  cancels, the cursor and each point said in a polite live region (`words.cursor`, `words.placed`).
- `IconButton::focusable(false)`: a button the pointer presses that the Tab order passes by.
  `spinner` is public, for an add-on's busy state.
- `EmojiPicker`: without `recent`, the recent emoji are kept in egui's persisted memory under
  `<store_key>.recent` (`emoji_recent_storage_id`), which eframe saves between runs, no longer in
  temporary data. The grid and the tabs are one Tab stop each, the cell last reached and the current
  tab, as the web's roving stops; the arrows walk the tabs, stopping at the first and the last; a
  cell's or a tab's focus outline is drawn inside it in `ring`.

### Add-ons

- `sokkel-egui-scene`: `SceneCanvas` picks the objects in turn with the arrows, each name said in a
  polite live region, and hands the selected one to the app's inspector on Enter
  (`SceneCanvasResponse::inspect`); `status(SceneStatus::Loading)` draws a spinner over the scene
  named by the loading word, and `SceneStatus::Failed` the failed word with Try again in place of it
  (`SceneCanvasResponse::retry`). The unavailable word is the catalog's ("This view cannot draw the
  scene."). The rotate tool draws three.js's view ring, turning the object about the line of sight,
  and its gray outline, a press inside it turning the object freely as three's trackball does.
  Surfaces take a specular light as three's standard material does (roughness 0.8), so the pictures
  are a little brighter where the sun meets them. `TransformTools` is one Tab stop, the focused or
  the pressed tool.

- `sokkel-egui-dock`: `DockLayout` draws where a dragged tab lands itself, as it does for the
  keyboard, and egui_dock draws no place of its own: a tab over the documents lights nothing and
  goes back where it was when let go, a tab over another tab lands before it at the insert line, and
  over a pane at its end. A pane's tabs stand as their icons (16, the title in a tooltip and as the
  tab's name) when their titles do not fit its strip and every panel there has one, as pane-tabs'
  do. A finger picks a tab or a strip's button up once it has held still on it for 300 ms (within
  8); a swipe sooner drags nothing. A layout remembered under a name asks every other window of the
  app that draws it to draw again when it changes, so it follows there. The drop edge's word is in
  `muted-foreground`, not `faint`.
- `sokkel-egui-charts`: `ChartSpec::label` names the chart for a screen reader, as the web's
  `label`: a chart is one image node (AccessKit) named by it, its tooltip and legend nodes of their
  own; a `ChartPanel` whose spec names none is named by its title, as the time series panel is. A
  sunburst names every slice of 18 degrees or more along its ring, as ECharts' `minAngle` does, a
  long name running over the slice's edges, and fades the names with their slices.
- `sokkel-egui-charts`: `TimeSeriesPanel` takes the frame's states: `figure` (a `PanelFigure` 4
  after the title, dropping to a line of its own under it when the two do not fit), `stale` and
  `stale_since` (the clock and since when in `warning-ink` after the title, none once failed),
  `failed` and `error` with `technical` and `retry` (the failure with its technical details and
  Retry in the chart's place, the legend left out), and the data view (`data`, on by default, and
  `default_data`: Data in the head, seen while the pointer is over the frame, shows each series'
  figure at each time as a table in the chart's place under `words.category`, `words.series` and
  `words.value`, and Chart brings the chart back); `show_response` draws it and answers a
  `ChartPanelResponse` whose `retry` says Retry was pressed. `view` holds the data view from the
  app, as the frame's `view` with `onViewChange`: the answer's `view` says what Data or Chart asked
  for. A legend table's names are buttons, as the list's entries are: a
  press, Enter or Space hides the series (its name struck through in the muted ink, its swatch
  hollow, its figures muted), hover or focus emphasizes it. `PanelWords` gains `failed`, `retry`,
  `stale`, `loading`, `data`, `chart`, `category`, `series` and `value`. A legend table writes a
  missing figure as the dash, `—`.
- The core lends a chart's frame the dashboard panel's pieces: `PanelFigure::size` and
  `PanelFigure::paint_at`, `StaleMark`, and `panel_failure`.
- `sokkel-egui-presentation`: `StepsSlide` centers its list in the rest of the slide under the
  header, as sokkel-ui's does now (its list is `flex-1 justify-center`), where it stood 32 under it.
- `sokkel-egui-presentation`: a slide's words are read by a screen reader, in the order the web's
  markup reads them, inside the stage's group: each layout's kicker and lines, its headline as a
  heading, a quote as a figure with its blockquote and credit, the steps as a list with the current
  one marked as the current step (AccessKit's `aria-current`), and the comparison's sides as
  sections; a preview stage is hidden. A deck says each move (`Slide 3 of 8: its title. Step 2 of
  4`) in a polite live region, whatever moved it.
- `sokkel-egui-presentation`: `Deck::presenter_window(true)` opens the presenter view in a native
  window of its own beside the app's, as the web's `presenterWindow`: P or the presenter view's
  button opens it (an egui viewport drawn with the deck, `Context::show_viewport_immediate`,
  1120 by 720 at first, titled `words.presenter`), and the deck in the app shows the slide alone
  for the audience. The window draws the same deck, the stage at two thirds, the aside and the
  controls on the page's ground, so the slide, the step, the captions, the notes and the time are
  the same in both; the deck's keys work in either window, F there puts that window in full
  screen, and P, its button or closing the window go back to the audience view. The deck not
  drawn closes it. Where egui opens no second window (`Context::embed_viewports`, as on the web),
  the presenter view shows in the deck, as without it. Storybook: Presentation/Deck/Presenter
  window.

## 0.43.0 (2026-12-17)

The first release: everything built so far.

### Foundations

- The tokens, paints and elevations sokkel-design resolves, copied in by `make tokens` and held to
  the contract by `make tokens-check`.
- Themes, both schemes, the densities' control sizes and the text size, all from the tokens.
- Text roles on the variable face's weight axis; the code face fills the symbols the sans lacks.
- Words as fields with English defaults under the catalog's message ids; en-US dates.
- Every widget named for a screen reader; the one size scale and the contract's callback names.

### Frame

- The shell: rail (collapsible, as a strip, resizable, groups in the reader's order, unread dots,
  flyouts), top bar, status line, page, page header, page state, section and banner.
- Below 768: the rail in a drawer, dialogs as sheets, controls a finger tall.
- Side panel, shell panel, detail pane, board item panel and pane tabs.
- The command palette on Mod+K: groups, tones, hints, key caps, ranks and an app's search.
- The settings dialog with the shared appearance rows and its search; the account menu.
- The keys and shortcuts dialog, the sign-in page and the kiosk frame.

### Fields and forms

- Text, secret, multi-line, number, slider, vector, color, date, time, date and time, period, money,
  money choice, one-time code, tags, repeat, computed, rating, yes-no, file and reference fields.
- Select, tree select, choice list, segmented, switch and checkbox.
- Field with its label, hint, required mark and issues; form bar; inline edit.
- Property rows and component sections for an inspector.
- Schema form: a form drawn from a JSON Schema.
- Search field, filter chips, filter bar and saved views.

### Overlays

- Dialog, confirm dialog, series scope dialog and their phone sheets.
- Tooltip with its arrow, sides and delay group; dropdown menu with submenus, checks and radios.
- Toast and toaster; emoji picker and color picker popovers.

### Data

- Data table: sorting, resizing, selection and Shift ranges, editing in place, trees, stacked rows
  and cards when narrow, row actions, pinned columns, sideways scrolling, loading and failed states.
- Tree with several choices, rename, lazy levels, search and moves; JSON tree.
- Description list, meta line, timeline, run timeline, agenda and week grid.
- Board with drag, lanes, limits and locks; task and item cards; asset and sortable grids.
- Stat, KPI row, meter, badge, chip, countdown, code readout, phone number, line items and log view.
- Markdown view: links, tags, mentions, callouts, tables, footnotes, images and tasks.
- Code editor: eight languages, schema checks and completion, find and folding.

### Messaging, media and walls

- Composer and message composer with mentions and attachments; letter; notification inbox; reaction
  bar; call tile, stage and bar.
- Clip and playback timelines, transport, waveform, lyrics, track list and media bar.
- Camera wall, camera control, video follow, picture zones, detection overlay, timeline and gallery.
- Status wall, alert ticker, departure board, line badge, service notice and freshness.

### Add-ons

- `sokkel-egui-charts`: one chart engine on the painter (lines, areas, bars, pie, heatmap,
  histogram, box plot, waterfall, funnel, gauge, radar, treemap, sankey, candlestick and more,
  linked and zoomed together) and the dashboard, stat and time series panels.
- `sokkel-egui-maps`: a vector street map in the tokens' colors, markers, legends, popups, basemaps,
  track, zone, link and coverage layers, follow, go-to, compass, coordinates and ruler.
- `sokkel-egui-graph`: ranked graphs, a force-laid network graph and an editable pipeline graph.
- `sokkel-egui-dock`: panes of tabs docked around documents, with drop edges and keyboard moves.
- `sokkel-egui-media`: artwork drawn from a seed and media cards.
- `sokkel-egui-scene`: a 3D viewport on wgpu with handles, the axis gizmo and transform tools.
- `sokkel-egui-presentation`: a 16:9 stage, slide layouts, kicker, lower third, chapter badge, deck
  and deck player.
- Two expression-language crates for the code editor's health-data languages.

### Examples

- The storybook: every part in every theme, held by snapshots.
- sokkel-ui's example apps ported one to one on simulated backends and checked by `make parity`.
- Three apps of egui's own: logs, planner and storage.
- `make apps` bundles each example app for macOS.
