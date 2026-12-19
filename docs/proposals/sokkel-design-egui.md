# sokkel-design: the egui side

Research notes for the shared design system, `sokkel-design`, from building sokkel-egui. They
answer the questions put by the sokkel-ui side. Nothing here changes either repository. The owner
decides.

## (a) What egui needs first, in order toward an app that follows the shell

The goal is an egui app built the way a web, Tauri or Electron app on sokkel-ui is built. That makes
the frame the first need, then the parts every page of that frame uses.

| Order | Part | Why it comes at this point |
|---|---|---|
| 1 | Shell, Rail (groups, collapse, resize), TopBar (trail, search, actions), StatusLine foot | The frame every page sits in. The storybook's own sidebar and toolbar are a first draft of Rail and TopBar. |
| 2 | PageHeader, Section, page states (empty, loading, error) | What every page starts with. |
| 3 | DataTable, list variant first | One table for every listing. Needs resizable columns, sort, select, a row height from `density.row`, and drawing only the visible rows. It is the largest single part. |
| 4 | Select, Dialog with SettingsDialog, DropdownMenu, Tooltip, CommandPalette | Overlays. egui's `Popup` and `Modal` exist, but focus and keyboard behavior need care. |
| 5 | The rest of the field family | Number, date and select fields. Input, TextField, Checkbox, Switch, Segmented and Tabs exist already. |
| 6 | Toast, Callout and Banner | Short messages. |
| 7 | Add-ons | Charts and maps have started; they grow as the patterns ask for them. |

## (b) Tokens that do not map to egui, or are missing

The resolver (`scripts/resolve-tokens.ts`, run by `make tokens`) settles every token but these. All
3910 colors it resolves match Chromium within 2/255 (`make verify-colors`).

| Token or value | Status for egui |
|---|---|
| `density.page-inset` | A `cqi` clamp, so CSS-only. egui has its wide and narrow ends and picks one by the available width. |
| `scrollbar` | CSS-only. |
| Parts tokens set to `currentcolor` (`section-head-ink`, `page-title-ink` in some themes) | No value to resolve. egui falls back to the color the part drew before. The spec should name that fallback per part. |
| `elevation-*` | Box-shadow strings with several layers. egui's `Shadow` is one layer, so the strings pass through unparsed. A structured value (x, y, blur, spread, color) per layer would be better. |
| `font-size-adjust` (mono by x-height) | Computed as a scale factor in egui, so it works, but only as derived arithmetic. |
| 154 of the 1119 distinct oklch values | Outside sRGB (mostly code colors in contrast and neon). They are clipped for egui, while a P3 screen shows the web more vivid. |

Missing as tokens, so each renderer guesses:

- **Control heights per size.** Button xs/sm/default/lg are 24/28/32/36 and Input is 32, fixed in the components. `density.control` exists, but Button and Input do not read it.
- **Focus ring.** Outline 2px in `ring` with a 2px offset; the invalid ring is 3px at 20 or 40 percent.
- **Disabled opacity** (0.5).
- **Motion durations and easing.** There are none; a renderer can use none of them.
- **Z-order** of overlays.
- **The spacing steps** components use (Tailwind's 0.25rem scale: `px-2.5`, `gap-1.5`). They are not in `tokens.json`.

The arbitrary hover mixes in the components, such as a secondary button's hover at
`color-mix(in oklch, secondary, foreground 5%)`, live in the components, not the tokens.

## (c) A spec format Rust can read

JSON per part, plus an index and a JSON Schema. serde reads it into typed structs, or a build step
turns it into Rust.

- **Refer to tokens by the resolved names** (`primary`, `radius-control`, `density.control`), never by CSS.
- **Give sizes as a token name or as px**, never as a class.
- **Write states as a map:** `state → { ground, edge, ink, ring }`, each a token name with an optional alpha, such as `"primary/80"`.
- **Write variants as the same shape keyed by name.**
- **Write words as `key → English default`**, the same keys on both sides.

One file per part keeps a change to one part to one diff. The index lists the parts and the
version.

## (d) Where it lives

A separate `sokkel-design` is the right home: tokens, resolver, principles, part specs and the
specimen list sit above both renderers. Each renderer generates from it and has its own drift check.

- **The resolver** (TypeScript today) can move there and publish `tokens.resolved.json` beside `tokens.json`.
- **egui would depend on it** as a crate `sokkel-design` that embeds the resolved file and the specs, or reads the published npm file.
- **The cost:** sokkel-ui is changing fast, and a token change becomes a change in two places, plus a version bump. Releasing sokkel-design and sokkel-ui at one version keeps that bearable.

## (e) What does not fit immediate-mode egui as written

1. **Styling that depends on context** (`:has()`, `in-data-[slot=button-group]`, a card with a head bar) is implicit in CSS. In egui every one must be an explicit option, so the spec should list these contexts as options of the part.
2. **egui wraps a row only before a child whose size it knows.** A part that grows to its content cannot wrap in a flowing row. Specs should give fixed sizes where a part sits in such a row (tiles, chips, badges).
3. **egui hands a child its parent's layout.** Every part that stacks sets its own layout. The renderer handles this; the spec need not mention it.
4. **Transitions and `animate-pulse`** become explicit animation in egui. Without motion tokens the durations are guesses.
5. **Focus.** CSS draws the ring on `:focus-visible` (keyboard only). egui draws it on any focus unless the renderer tracks how focus arrived.
6. **Responsive breakpoints** (`max-md:min-h-finger`) work in egui from the available width. The spec should state the breakpoints as values (768 and the finger size 44).
7. **Fonts apply one frame after they are set.** An egui-only constraint, already handled.

Density, the radius ladder and the parts tokens fit well once resolved. They are plain numbers and
colors per theme, scheme and density.

## Specimens

egui already renders one: `examples/storybook/tests/snapshots/`, every story in tidevann light, the
foundations in tidevann dark, the sample in steel, and every theme's colors in both schemes. A fixed
specimen list from sokkel-design maps onto those tests one to one, so the side-by-side comparison
needs only the Storybook side.

## (f) Feedback and states: where egui draws what fits

From closing the gaps in banner, problem, page state, toast, tooltip and the dashboard panels (against
sokkel-design 38132e8). Each entry says what egui draws in place of what the contract asks, and
what the contract could say instead. Nothing here changes either repository.

### (f1) A banner's lone dismiss, wrapped

`Banner` gives its actions `ms-auto` but not the dismiss. Where the strip is too narrow for the
words' 256 and a dismiss with no actions, the web wraps the dismiss to the start of the next line,
under the mark, while with actions it ends their line. egui puts the dismiss at the end of the
second line in both cases, as `banner.json` says of the actions ("pushed to the row's end, and to a
line's end when they wrap"). The contract could say the dismiss goes with them: `ms-auto` on the
dismiss too, or the two in one end group.

### (f2) A tooltip's finger hit area belongs to its trigger

`tooltip.json` gives the trigger a `spacing-finger` hit area below 768, centered, keeping its drawn
size. egui's tooltip is laid on a `Response` after its trigger was laid out and sensed, so it cannot
widen what the trigger takes. egui's controls already take a finger on a phone themselves (a button
grows to `spacing-finger`, and `IconButton`'s `xs` keeps its size with a finger-square hit area), so
every trigger the library draws has one; a trigger an app draws itself has what the app gives it.
The contract could name the finger hit area as the trigger's (parts/button and the parts that draw a
trigger) rather than the tooltip's.

Answered in sokkel-design 63cb622 (#485), decision 15: accepted. The hit area is the trigger's own,
given by the part that draws it; where a tooltip is laid on its trigger after the trigger was drawn
and sensed, as in immediate mode, it cannot give one, and a trigger the app draws itself takes its
finger hit area as the library's own controls do (`anatomy.trigger`). The drift entry is removed.

### (f3) Toasts by keyboard, as AccessKit has them

`toast.md` makes each toast a dialog named by its title (an alert dialog at high priority) in a
region named `words.region`, a high priority toast also said through a hidden alert while focus is
outside the toasts. egui gives the region AccessKit's region role with a polite liveness, each
toast a dialog or alert dialog node named by its title with its description, and a high priority
toast an assertive liveness of its own in place of the hidden alert. egui moves the focus before a
part hears the key, so Tab past the last toast (or Shift Tab before the first) rests on the next
control for one frame before the focus goes back to where F6 took it from, and Escape is heard as
the focus leaves the toast it was in. Nothing for the contract to change unless it wants the
assertive node named as the high priority form.

## (f, continued) The app frame: where egui draws what fits

### (f4) A page's stated trail reaches the top bar a frame late

`patterns/shell` has a page state its trail for the top bar (`useShellTrail`), and the bar draws
it. In egui the shell draws the top bar before the page, so a page states its trail
(`PageHeader::in_shell`, or `state_shell_trail`) into the frame's memory and the bar reads what was
stated last frame; when the trail changes the frame is discarded and drawn again, so no frame shows
the old trail. Nothing for the contract to change, unless it wants to say the trail may come from
the route rather than the page, which would let a renderer draw the bar first without a second pass.

### (f5) A dialog's first control takes the focus the frame after it opens

`dialog.md` gives the focus to the body's first control (or to the confirm with `initialFocus`) as
the dialog opens. egui moves the focus among the controls that asked for it in the last frame, and
the modal layer that keeps the page out of reach is only known after the frame that opened it, so
the focus lands the frame after opening (and Escape, Tab and Enter are heard from then). No frame is
drawn between the two. The contract could note that a renderer may give the focus one frame late.

### (f6) The settings search finds rows by drawing them unseen

`settings-dialog.md` narrows the column by every setting's words, which the web reads from its
`groups` data. egui's sections draw their rows with code (`setting_row`), so the dialog learns
which sections match by calling each section's rows once more, unseen and off screen, counting the
rows the search keeps. That is right for any number of settings an app has, but it calls the app's
row code twice a frame while a search holds words. The contract could let a renderer take a
setting's words as data beside its control, as `settings-dialog.json` already models them.

## (f, continued) Money: where egui draws what fits

### (f7) Sums are written from CLDR data egui carries, not from `Intl`

`money.md`, `money-field.md`, `money-choice-field.md` and `line-items.md` write each sum as
`Intl.NumberFormat` writes it in the locale (`formatMoney`, `currencyMark`, `moneyNumber`). egui has
no `Intl`, so `MoneyFormat` carries what a sum needs of the locales it knows, as CLDR has them:
the decimal and group marks, where the currency's mark stands and the symbols each writes its own
way, for en-US, en-GB, nb-NO, sv-SE, da-DK, de-DE, fr-FR and ja-JP, and the exponent, symbols and
English name of sixteen currencies. Another locale is written as en-US, another currency as its
code with two decimals, and `display` name in a locale other than English names the currency by
its code. Every sum in the parts' samples and stories reads the same as on the web. The contract
could carry the locale data itself (per locale: the marks, the mark's place and spacing, and the
symbols that differ from en-US; per currency: its exponent and symbols), so a renderer without
`Intl` writes the same sums from data rather than from a table of its own.

### (f8) A sum takes the ink and text of what holds it as options

`money.json` gives the sum `ink: inherit` and the text of what holds it, as CSS inherits both.
egui hands a widget no ink or text from its parent, so `Money` takes the `Ui`'s text color and the
body's text (`text.sm`) unless given (`role`, `weight`, `ink`), and the parts that hold a sum give
it theirs: a list row's aside (`RowAside::Money`) the help text in `muted-foreground`, line items
the body text with `good-ink` for a credit and 600 for the total. A stat tile's value is the sum as
`MoneyFormat::write` writes it, in the stat's own type. As (e) 1 says, the contract could list the
holders a sum stands in (a stat's value, a table's cell, a row's aside) with the ink and text each
gives it.

### (f9) A money field cannot ask a phone for the decimal keyboard

`money-field.json` asks for the decimal keyboard on a phone while the currency has decimals (the
web's `inputMode`). egui's text input has no input mode to hand the platform's keyboard, so a phone
shows its own text keyboard; what is typed is read the same either way. The contract could mark the
keyboard as a renderer's choice (`rendererSpecific`) rather than part of the input's anatomy.

## (f, continued) Map controls: where egui draws what fits

From map-note, map-layer-toggle, map-search, map-area and swatch-picker (the basemap gallery is a
swatch picker). The note, the layer toggle and the swatch picker draw as the contract has them;
what follows is where the map's input reaches egui differently.

### (f10) The map is not a focus stop, so an area's keys are heard while nothing has the keyboard

`MapArea.tsx` hears Enter (draw in the middle of the view) and Escape (stop drawing) on the map's
own container, which the browser can focus. egui's map is a sensed area, never a focus stop, so
the area hears the two keys while no control has the keyboard: a field, a menu or a handle that
has it keeps them. When a control has the focus, Escape first takes the focus from it and a second
Escape stops drawing, as on the web when the focus was in a control over the map. The contract could say the keys are
the map's while the focus is on it or on nothing.

### (f11) Drawing holds the map still from the frame after it is turned on

`MapArea.tsx` turns MapLibre's drag pan off while drawing. In egui the map takes its pan buttons as
it is laid out, before the area tool (drawn over the map once it has a size) says it is drawing, so
the map reads the tool's hold from the last frame. A press in the frame drawing turns on still
draws (the area starts from the press's origin, and egui waits its drag threshold before either
moves), so nothing pans under a drag that draws. Nothing for the contract to change.

### (f12) A place search asks the app through state rather than an async callback

`MapSearch` takes `search(query, signal)` and awaits it, aborting a stale query. egui's parts own no
tasks, so `MapSearch` returns the query to ask (`MapSearchResponse::ask`, after the same debounce
and minimum length) and the app answers when it can with `MapSearchState::answer(query, places)`
or `fail(reason)`; an answer for a query no longer typed is kept but drawn stale, as an aborted
one is dropped on the web. The list over the map is a foreground area kept within the map's
rectangle rather than a portal into the map's container. The contract could describe the search as
query out, places in, leaving how a renderer waits to the renderer.

## (f, continued) Codes, time, a phone number and a screen's panel

From building the one-time code field, the phone number, the code readout, the countdown and the
shell panel (against sokkel-design 5cddba1).

### (f13) A one-time code field without the platform's code hints

`one-time-code-field.json` reads the code from one input with `autocomplete="one-time-code"` and
`inputmode="numeric"`, so a phone offers the code from a message and brings up its number pad.
egui's input has neither: it asks the platform only for a text or a password keyboard
(`IMEPurpose`), and AccessKit has no autocomplete hint. egui reads the typing, an IME's commit and a
paste itself into the places; its caret stays at the code's end (a character typed goes into the
next place, Backspace takes the last one away), and a paste is taken whole when each of its
characters is (its separators left out: any space, the hyphen, the dashes U+2010 to U+2015 and
the minus sign, `code_from_paste`, as the web's `codeFromPaste`) and refused otherwise, as sokkel-tui
reads it. The contract could
move `autocomplete` and `inputmode` to `rendererSpecific.sokkel-ui`, and say how a paste with a
character the places do not take is met, which input-otp's pattern decides on the web.

### (f14) A screen's panel reaches the shell a pass late

`shell-panel.md` portals a screen's panel into the shell's panel box while the screen is mounted.
In egui the shell lays its frame out (the column, or the sheet below 1024) before the page part
draws the screen, so `ShellPanel` claims the panel in the frame's memory and draws into the room
the shell left for the claim it found on the last pass; a claim that is new or changed (a panel
handed over, opened, closed or renamed) discards the pass and has it drawn again, as the trail of
(f4) does, so no frame shows the app's panel where the screen's belongs. The open column's edge and
toggle are drawn after the page, over the screen's panel, and the sheet's scrim and ground before
it. The toggle's answer (`onOpenChange`) is heard by the screen on the pass after the press, which
is also drawn again. egui's shell has no `panelStrip` yet, so the panel's tabs in the strip are not
drawn. Nothing for the contract to change, unless it wants to say a renderer may take a screen's
panel as stated data beside the route, which would let it lay the frame out once.

### (f15) A countdown's moments and its end, as egui hears them

`countdown.json` takes `start`, `end` and `now` as moments (a date, milliseconds or an ISO 8601
instant) and calls `onExpire`. egui takes milliseconds since the epoch (the app parses an instant
it holds as text), and answers `expired` on the frame the time runs out, or on the first frame when
it has run out already, once for each end, in place of a callback. Without `now` it reads the
clock and asks to be drawn again every 250 ms until the end. The contract could type the moments as
an instant rather than text, so each renderer reads them as its platform holds time.

## (f, continued) Fields: where egui draws what fits

From building the shared field options (the required word, the fallback, the note, the key hint,
busy, issues with their details and actions, the issue mark held from outside, the reason), the
text field, the secret field, the select, the yes or no field and the number field's reason
(against sokkel-design 7f94c6b).

### (f16) A text field in a row is 280 wide unless given a width

`text-field.json` says the field fills the room it is given. Down a column egui gives a part the
column's width, and the field fills it. Across a row egui gives each part what is left of the row
as it is laid, not a share of it, so a field that filled it would take the whole row and leave
nothing for the parts after it; there the field is 280 wide unless given a width, as egui's
`Input` already was. The contract could say a field in a row of parts takes the width the row's
layout gives it, leaving how a renderer shares a row to the renderer.

### (f17) A select's highlighted row is drawn, not focused

On the web Base UI moves the focus to the highlighted row, so a screen reader reads each row as the
arrows reach it. egui's popup takes no keyboard focus of its own: the trigger keeps it while the
list is open, the arrows, Home, End and typing move a highlight the select holds, and Enter or
Space chooses it. AccessKit has an active descendant, but egui gives a widget no way to name one,
so a screen reader hears the rows only as the pointer or a press reaches them. The list also opens
on a press's release rather than on its start (egui's toggle), and is laid out unseen in the
frame it opens, so it shows a frame after the press, over the trigger when a pointer opened it and
the whole list has room there. The contract could say the highlight may stay with the trigger,
the highlighted row named to assistive technology where the toolkit can.

### (f18) What a screen reader hears of a field is said through its parts

The web says a required star's word in a visually hidden span, `aria-busy` on a busy control, and
points the control's `aria-describedby` at its description, help, fallback and reason. egui has no
hidden text and no `aria-busy`: the label says the word after its text (`Owner required`), a busy
text field is held read only with its spinner and says nothing more, and only a shut field's
reason is a description (AccessKit's), on the field's one stop. The contract could list what each
renderer must say and leave how to the renderer.

### (f19) An issue's actions are answered, not called

`Issue.actions` are `{ label, icon, onClick }` on the web. egui's parts hold no callbacks over a
frame, so a `FieldIssue` carries its actions' words and a field answers the one pressed in
`FieldOutput::action`, as the issue's place (the error first) and the action's; the app does what
it means. Icons on actions are not drawn. The contract could type an action by its words and an id
the renderer reports back, leaving the call to the app.

## (f, continued) Dates, times and periods

From closing the date field, the time field and the period picker (against sokkel-design de9caa2).

### (f20) A typed field's own issue is answered each frame

`date-field.json`, `time-field.json` and `period-picker.json` tell `onIssueChange` the field's own
issue (text that does not read, a value out of its bounds, a typed id of another type) each time it
changes, and null once it is gone. egui's parts hold no callbacks, so `DateField::show_full`,
`TimeField::show_full` and `PeriodPicker::show_full` answer the issue on every frame it holds, and
`None` once it is put right; an app counts it as it would a value. The issue is answered at once,
before the field says it (once the field is left), as the web tells it. The contract could describe
the field's own issue as state the field gives out, leaving how a renderer hands it over to the
renderer.

### (f21) A zone's offsets come from the app

`date-field.json` reads an instant (`valueAs="instant"`) as its day in an IANA `zone`, which the web
works out with `Intl`. egui carries no zone database, and Rust's standard library has none, so
`DateField::instant` takes a `Zone`: `Zone::utc()`, `Zone::fixed(name, minutes)`, or
`Zone::with_rules(name, offset)`, where the app gives the zone's offset at each moment from the
database it carries. A day's first moment is then found as the web's `instantOf` finds it (a first
moment the clock skips moved on by the gap, one it shows twice taken at its first). The contract
could say `zone` names the zone and a renderer may be given its rules by the app.

### (f22) An open picker takes its keys from the input

On the web the calendar and the time list take the focus when they open (the chosen day, the
chosen time), and the arrows move the focus among their buttons. egui's popup is an area with no
focus of its own, so while it is open the field takes the arrows, PageUp, PageDown, Home, End,
Enter, Space and Escape before the input reads them, and moves a place of its own that the calendar
or the list rings, the focus staying where it was (the input, or the pick button); Escape closes it
and puts the focus on the pick button, as the web does. A screen reader hears the ringed place as
the list's option or the calendar's day, not as the focused control. The contract could say the
picker's place may be held by the field rather than by focus.

### (f23) The calendar draws at once

`date-field.json` draws a spinner, 224 by 288, in the calendar's place while the web loads its
calendar and date library the first time (`prefetchCalendar`). egui's calendar is part of the
library and draws on the frame it opens, so there is no loading state. The contract could move the
`spinner` piece and `calendarLoading` to `rendererSpecific.sokkel-ui`.

## (f, continued) Answers asked again, chosen from a tree, and emoji kept

From closing the computed field, the repeated group, the tree select and the emoji picker (against
sokkel-design b5eead5).

### (f25) A tree select's levels and search come back as state

`tree-select.json` takes `loadChildren` and `search` as callbacks the select awaits, and keeps the
levels it loaded for the next time the popover opens. egui's parts own no tasks, so `TreeSelect`
answers what it asks: `TreeSelectResponse::load` names the nodes whose children are wanted and
`TreeSelectResponse::search` the query to answer, each once, and the app puts what came back in the
`TreeLoads` and the `TreeSearch` it hands the select (`lazy`, `search`), as the tree takes them
(f12 did the same for a place search). Because the app holds the loads, they are there when the
popover opens again without the select keeping a copy. The contract could describe the two as asks
out and answers in, leaving how a renderer waits to the renderer.

### (f26) A repeated group's grip drags with the sortable row's engine

`repeated-group.json`'s grip (inside a `RepeatedDrag`) lifts the row and moves the others aside,
and a finger holds the row a moment before it lifts. `RepeatedGroup::grip` puts the rows in
egui's `SortableRow`: a dragged row stands at 40 percent where it will land, the others moving
aside, and a copy follows the pointer as the web's drag overlay draws it (a card the row's size on
`card` with the pop shadow, the row's name in a chip along its top), since the row's own fields
cannot be drawn twice in one frame. egui hears a touch as a pointer, so the grip tells a finger by
the touches egui reports and waits for it to hold still 300 ms within 8 px (the web's `HOLD` and
`HOLD_TOLERANCE`) before the row lifts; a finger that strays first lifts nothing, though the swipe
does not scroll the form either, as the grip keeps the drag it began on. The arrows move a focused
grip's row a place, the focus following it, and Space or Enter picks the row up to carry with the
arrows and puts it down, Escape putting it back, as `SortableGrid`'s cards are carried. The grip is
named by `sortable.move`. Nothing for the contract to change.

### (f27) A repeated group's title takes the focus only when asked

The web's title is `tabIndex={-1}`: a form's issue count focuses it, and Tab passes it by. egui has
no focus that only a script reaches, so the title given `title_id` senses nothing, and while the
app's request has put the focus on it, it keeps it as a stop for that frame only; Tab from it goes
on to Add. Nothing for the contract to change.

### (f28) The emoji picker keeps its recent emoji in egui's persisted memory

`emoji-picker.json` keeps a person's recent emoji under `storeKey` (`<storeKey>.recent`) when the
app does not hold them, in the browser's storage. sokkel-design settled where a native renderer
keeps them: in its toolkit's store saved between runs. A picker without `recent` keeps them in
egui's persisted memory under `<store_key>.recent` (`emoji_recent_storage_id`), which eframe saves
in the app's storage, as the dock layout keeps its layout, and answers every pick with the new list
(`EmojiPickerResponse::recent`, the web's `onRecentChange`) for an app that keeps them itself. Skin
tones and the flags made of two letters still wait on egui shaping emoji sequences, as the spec's
note records.

## (f, continued) Menus, buttons and dialogs: where egui draws what fits

From closing the dropdown menu, the button, the tooltip, the dialog, the settings dialog and the
toast (against sokkel-design 5f6e6e0).

### (f45) A dropdown menu's keys ride egui's own menu focus

`dropdown-menu.json` highlights a row by the arrows, Home, End and typing, and Base UI moves the
focus to the highlighted row. egui's menus already move the focus among a menu's rows with the
arrows, into a submenu with ArrowRight and back with ArrowLeft, so `DropdownMenu` keeps that and
adds the rest: ArrowDown, ArrowUp, Enter or Space on the trigger open it with the first row (the
last on ArrowUp) focused, the arrows stop at the first and the last row where egui would go round,
Home and End reach them, typing moves to the next row whose label starts with what was typed, and
Escape and a row chosen by the keys give the focus back to the trigger. The pointer lights the row
under it without taking the focus, so a row the keys reached and one the pointer rests on are both
lit until the pointer moves. Nothing for the contract to change.

### (f46) A menu's trigger takes its finger hit area itself

`dropdown-menu.json` gives the trigger a `spacing-finger` hit area below 768 (`sizes.trigger`).
As with the tooltip (f2), egui's menu is shown for a trigger already laid out and sensed, so it
cannot widen it. The library's triggers take a finger themselves: a button grows to
`spacing-finger`, and `Button` and `IconButton` at `xs` keep their size with a finger-square hit
area. The contract could name the hit area as the trigger's (parts/button) rather than the menu's.

Answered in sokkel-design a0d31a7 (#489), decision 15's follow-up: accepted for a trigger the app
draws itself, as f2, which immediate mode forces; the trigger's anatomy says it takes its finger
hit area as the library's own do. The ground that the library's triggers take one held only for
`Button` and `IconButton`: the triggers parts drew by hand took none, which egui does not force, so
it was drift, closed as of 8bca380 (PR 149). `finger_hit` senses each with a finger square on a
phone and is public for an app's own trigger, and the menu stands by the trigger as drawn. No drift
entry is left.

### (f47) A button's focus ring follows the last press, as egui has no focus-visible

`button.json` draws the ring on keyboard focus only (`on: keyboard`, the web's `:focus-visible`).
egui gives a widget the focus on a press too and does not say how the focus came. The library
remembers whether the last press was a key's or the pointer's and draws a button's ring only after
a key, so a button pressed by the pointer wears no ring while Tab onto it shows one; a focus the
app gives before anything is pressed shows, as a browser does. Nothing for the contract to change.

### (f48) The nested shade comes a frame after the question opens

`dialog.json` lays `shade/40` over a dialog while a dialog it opened stands over it
(`data-nested-dialog-open`). egui knows which modal is on top from the last frame, so a `Dialog`
draws the nested shade from the frame after the question over it opens; no frame shows the question
without it once it has settled. The contract could note that a renderer may draw the shade a frame
late.

### (f49) Settings open as the app's state, not as a route

`settings-dialog.json` opens on its own route (`#/settings`) over the page, closing back through
the history. A native app has no address bar or browser history: `SettingsDialog` is open while the
app says so, and going back is the app's own back stack. The contract could move the route to
`rendererSpecific.sokkel-ui` and say a renderer without routes holds settings as open state.

### (f50) egui's stories keep their names in words

The specimens pair stories by sokkel-ui's paths (`Primitives/Menus/DropdownMenu`,
`Patterns/Dialogs`, `Apps/Settings`). egui's storybook names its stories in words, grouped as the
library's parts are (`Primitives/Menus/Dropdown menu`, `Primitives/Overlays/Dialog`,
`Patterns/Settings dialog`), and its snapshots are named after them. The contract could let a
renderer give its own path beside each specimen, as `sources` names a renderer's files, rather than
ask its stories to take sokkel-ui's names.

## (f, continued) The presentation parts

From building sokkel-ui's presentation package (against sokkel-design 0cc1f14): the stage, the slide
layouts, the kicker, the lower third and the chapter badge, in the add-on `sokkel-egui-presentation`.

### (f30) The stage scales what it draws, not a transform

`deck.json`'s stage lays a slide out on a canvas of 64 by 36 rem and scales the canvas with a CSS
transform. egui has no transform for part of a `Ui` that keeps text sharp (a layer's transform
scales the glyphs already drawn), so `Stage` fits the 1024 by 576 canvas to its box and every slide
layout multiplies its lengths and type sizes by the canvas's scale (`SlideCanvas::px`); the text is
laid out at the size it is drawn. The lower third's and the chapter badge's container queries read
the canvas's width, 1024 on a stage, as the web's `@container` on the canvas does. A free slide's
body is the one place the app draws for itself: `Slide::body` hands it a `Ui` spanning the room left
on the screen and the view with the scale, so a chart lays itself out at the size it is drawn,
where the web lays the chart out at the canvas's size and scales it. The stage is a theme scope of
the page's theme in the dark scheme (`sokkel_egui::scope`). The contract could say that a renderer
may scale the slide's sizes rather than the drawn slide.

### (f31) A title over a picture takes the picture, the position and the held room from the app

`lower-third.json` and `chapter-badge.json` place themselves in a video player's overlay, read its
playhead, and keep above `--video-bottom-held`, which the player publishes. egui's `VideoPlayer`
hands its layer the picture's rect and keeps no playhead of its own, so `LowerThird::show` and
`ChapterBadge::show` take the picture's rect and the scale (1 over a video), `LowerThird::span` takes
the position with `from` and `to`, and `LowerThird::held` the room held at the foot (on a stage the
`SlideView` carries it). `onOpenChange` is `LowerThirdResponse::changed`, told once each time the
position enters or leaves the span. The card's blur behind it is not drawn: egui has no backdrop
filter, so the card is `terminal/80` alone, which keeps its contrast on the paints' own reading.
The contract could name the player's held room and position as what a renderer hands its overlays.

### (f32) The chapter badge finds its chapter itself

`chapter-badge.json` finds the chapter playing with the core's `chapterIndex` over `MediaChapter`s.
In sokkel-egui the chapters' arithmetic is the media add-on's (`sokkel_egui_media::chapters`), and
an add-on depends on the core alone, so `ChapterBadge::chapters` takes each chapter as its title and
start and finds the one playing with its own `chapter_at`, the same rule (the last started, none
before the first). The contract need not change; sokkel-egui may move the chapters into its core.

### (f33) Where the presentation specs and sokkel-ui's code differ, egui draws the code

sokkel-egui draws the presentation parts as sokkel-ui's package draws them. Where the specs as
written differ from it, egui follows the code, and the specs could be brought in line:
1. The lower third's kicker is semibold (600, spec 500) and its headline bold (700, spec 600); the
   chapter badge's number is bold (700, spec 600) and its title semibold (600, spec 500); the quote's
   name is bold (700, spec 600).
2. The steps slide's list stands under the header, 32 below it: the list has no `flex-1`, so its
   `justify-center` does not center it in the rest of the slide as `steps-slide.json` says.
3. A step's tile, the comparison's panels and every overlay are rounded by `radius-surface` at the
   canvas's scale, as the web's rem-sized radius scales with the canvas.

### (f34) A picture slide's picture is a texture or the app's drawing

`picture-slide.json` takes `src`, an address the browser loads. egui loads no pictures by address in
its core, so `PictureSlide::texture` takes a texture the app loaded and its size, covering the slide
(cut to its middle) or fitting inside it on the terminal ground (`fit_picture`), and
`PictureSlide::picture` takes the app's own drawing in its place, as the web's `picture`. `alt` is
said as an image to a screen reader. The contract could say a renderer may take the picture itself
rather than its address.

### (f35) The deck's slides are drawn by the app, its state answered each frame

`deck.json` takes each slide's content as a node. egui draws as it goes, so `Deck::show` takes what
the deck must know of each slide (`DeckSlide`: its steps, notes and title) and a closure that draws
slide `index` on the stage at the `SlideView` it is given, called again for the presenter's next stop
with `view.preview` set; an overlay (a chapter badge) is drawn by the same closure. The slide, the
step and the view are held by the app (`Deck::stop`, `Deck::view`, as `&mut`) or by the deck (with
`default_stop` and `default_view`), and each change, by a key, a button or a cue, is answered once in
`DeckResponse` (`slide_changed`, `step_changed`, `view_changed`), as the web's `on*Change`. The stage
is the deck's one stop for the focus, ringed as the web rings the region; the keys work while it or
one of the deck's buttons has the focus, Space on a focused button pressing it. A screen reader hears
the stage as the slide's group, "Slide 3 of 8: its title. Step 2 of 4"; egui has no live region, so
it is said as the focus reaches the stage rather than as the deck moves. The contract could say that
a renderer may hand a slide's drawing to the app.

### (f36) Full screen and the caption settings are the app's

`deck.json` goes full screen through the browser and keeps the captions' on and off in the viewer's
caption settings (the video player's store). A native window's full screen is the app's, and egui's
`VideoPlayer` already leaves the caption settings to the app, so `Deck` asks: `fullscreen` in the
response when F or the button is pressed, `captions` when C or the button is, and draws as the app
says with `Deck::fullscreen` and `Deck::captions_on`, the captions in the `CaptionStyle` the app keeps
(`Deck::captions`). In full screen for the audience the deck fills what it is given with the stage
alone on the terminal ground, and a press on the stage's start third goes back, elsewhere on. The
caption is drawn by the video player's own painter (`captions::paint_cue`, moved out of the player),
2.5% of the canvas from the stage's foot (16 at the least), at the caption size against the canvas's
width; the room it holds, two lines at 1.35, is the `SlideView::held` a lower third keeps above.
The contract could name full screen and the caption settings as what a renderer asks its app for.

### (f37) The deck player keeps the narration's clock and the app plays it

`deck-player.json` plays its narration in an audio element and reads its position each frame.
egui plays no sound, so, as sokkel-tui's c114 reads it, the app plays the narration and
`DeckPlayer` follows it: it holds the position and whether it plays (`&mut f64`, `&mut bool`), moves
the position by the frame's time while it plays and stops at the duration, and answers `playing`
(the play button, `K` while the deck has the focus, and the end) and `seek` (a deck key or button,
landing on a cue, or the scrubber) so the app starts, pauses and seeks its sound; an app with the
sound's own clock sets the position from it every frame instead. Under the deck's controls the
narration is a card, as sokkel-ui's `AudioPlayer` card variant draws it (sokkel-egui has no audio
player yet, so the deck player lays the card out from the media controls): the play button and the
seek slider with the app's waveform and the time, the card named `deckPlayer.narration`. Asked for: the spec to say the
audio element is the renderer's, as sokkel-tui asked, and `K` as the play key.

## (f, continued) Data views: row actions, a JSON tree's counts and a tree's rows

From closing the table's row actions, the JSON tree, the run timeline's handle and the tree's
choice and fade (against sokkel-design 5f6e6e0).

### (f60) A folded list's count says its items

`json-tree.md`'s anatomy says a folded list shows "the bare number", while the part's words carry
`items` ({count} item, {count} items, `jsonTree.items`) and sokkel-ui's `JsonTree` writes a folded
list with `words.items`. sokkel-egui follows the words and the web: `[ 3 items ]`, grouped
(`1,200 items`). The contract could say the same in its anatomy and its cells note.

### (f61) A tree's rows are reached by the arrows alone

The web's tree is one Tab stop whose rows a screen reader can still focus each, as `tabIndex={-1}`
treeitems. egui has no focus that Tab passes by but a reader reaches, so sokkel-egui's `Tree`
makes only its stop focusable; a reader hears the stop and moves with the arrows, which move the
focus row by row, each named as a tree item with its chosen state. Rows out of view are not drawn
(a few rows round the view are), as the web windows a long tree, so a tree of tens of thousands of
rows stays fast. The contract could say that a renderer without such focus may make the stop the
only row a reader focuses directly.

## (f, continued) Data views: what egui draws in their place

From closing the markdown view's images and footnotes, and from the asset grid's and the reaction
bar's notes (against sokkel-design 5f6e6e0).

### (f62) Math is its source in the code face

`markdown-view.json` draws `$...$`, `$$...$$`, `\(...\)`, `\[...\]` and a `math` fence with KaTeX,
a formula that does not parse as its source in the failed ink. egui lays out text in runs and has
no TeX layout, and carrying one (its fonts, its boxes and glue) is far past what a renderer of the
contract should hold. sokkel-egui's `Markdown` leaves math as written, in the sentence or the
paragraph it stands in. The contract could let a renderer without TeX draw a formula as its source
in the code face (a display formula as a code block without a copy), and say so under
`rendererSpecific`, as it says the web's KaTeX.

### (f63) An image inside a sentence is its alt text and address

The web sets an image inline, on the sentence's line. An egui galley holds glyphs only, so
sokkel-egui's `Markdown` draws a paragraph of images alone as the images, each at its own size and
at most the view's width (`Markdown::images`, from egui's image loaders, which the app installs),
and an image among words as it draws every image with `images` off: its alt text and its address.
The contract could say that a renderer which cannot place a picture in a line of text draws it so.

### (f64) An asset's kind icon at the icon font's stroke

`asset-grid.json` draws a thumb's kind icon half the thumb wide and thin (`stroke-[1.25]` on
Lucide's 24 grid). egui draws Lucide from its icon font, whose glyphs are filled outlines of the
2 stroke, so the icon scales with the thumb at the font's one weight and cannot be thinned. The
contract could leave the stroke to the renderer where its icons come from a font, or name a light
icon face for renderers that draw icons as text.

### (f65) A reaction drawn from an emoji sequence is not offered

`reaction-bar.json` offers any emoji, skin tones and flags among them. egui shapes no emoji
sequences (a modifier or a joiner after a base, two regional letters), so it would draw a skin-toned
hand or a flag as its parts. sokkel-egui's reaction bar and its picker offer only emoji of one code
point (with an optional variation selector) that its fonts draw; a reaction an app hands in that
is a sequence still draws as its parts. The contract could let a renderer that cannot shape a
sequence leave it out of what it offers, and say that apps hand such a renderer reactions of one
emoji.

## (f, continued) The chart's shared look

From closing the gaps sokkel-design lists for sokkel-egui's `chart` (against sokkel-design 5f6e6e0):
the run states' status colors, the steps, targets and marks, the tooltip on the popup's look, the
axis pointer, and a legend whose entries hide and emphasize their series.

### (f75) What a legend hides and emphasizes is the spec's, kept by the frame

`chart.json` lists `hidden` (and `hovered`) beside the spec's options, and sokkel-ui passes them to
`Chart` as props apart from the spec, held by the `ChartFrame` around it. egui's `Chart` takes the
spec by reference and draws as it goes, so `ChartSpec::hidden` and `ChartSpec::hovered` carry them,
every kind reading them there; `ChartPanel` keeps a `LegendState` in egui's memory, answered each
frame by its `ChartLegend`, and draws a copy of the spec with them while the reader has hidden or
emphasized something. An app with its own legend keeps a `LegendState` and sets the two on its spec.
Emphasis is drawn a frame after the legend answers it, as the legend is drawn under the chart; the
pointer over a line's point or over a bar emphasizes its series at once, as ECharts' `focus:
'series'` does. The contract could say the two are state a renderer may hold with the spec.

### (f76) The legend as a table hides nothing yet

`time-series-panel.json`'s legend in `table` mode is parts/chart's legend drawn as a `DataTable`,
each series' name a button that hides it and emphasizes it, as the list's entries do. sokkel-egui
draws the table with its core `DataTable`, whose cells are drawn rather than laid out as widgets, so
a name cell cannot be a button; the list mode's entries hide and emphasize (`ChartLegend`), the
table's rows only show their figures. Either the core table grows a cell that is a toggle with its
hidden look (struck through, its swatch hollow), or the contract lets a renderer's table legend
leave hiding to the list.

Built since: the table's name cells are the core table's `Cell::Slot`, each a button drawn by the
legend that hides and emphasizes its series as the list's entries do, so nothing here is asked.

### (f77) A chart's export is the app's

`ChartFrame` exports its chart as SVG or PNG under `file`, the title and legend drawn into the
image, and with `fullscreen` the page takes the screen while the chart's window is open. An egui
chart is shapes painted for the frame, with no SVG to write, and the core reads and writes no
files, so sokkel-egui's panels have no Export menu: an app that exports asks egui for a screenshot
(`ViewportCommand::Screenshot`) and saves it where its own file dialog says. Expanding opens the
panel in its window through `PanelMenu::expandable`; whether that window takes the screen is the
app's viewport's. The contract could mark `file` and `fullscreen` as the web's.

### (f78) A drag across linked panels zooms them, by touch too

`chart.json`'s `linked` and `candlestick` kinds zoom by dragging across a panel, by a pinch or Ctrl
and the wheel, and by the slider under the last panel; on the web a finger dragged across the chart
still scrolls the page (`preventDefaultMouseMove: false`). egui gives a drag to one widget, so a
drag that starts on the panels moves the part in view, by mouse or finger, and the page does not
scroll under it; a pinch and Ctrl with the wheel zoom about the pointer, as `zoom_delta` reports
them. The slider's handles are drawn as grips 8 wide on the card, edged in the muted ink and the
foreground while held, not ECharts' handle icon. The contract could say a native renderer's drag
belongs to the chart.

## (f, continued) The stat panel's link, menu and target

From closing sokkel-ui's `StatPanel` (against sokkel-design 5f6e6e0): the tile as one link or button,
its menu, a title on two lines, the sparkline at a quarter with a target, and the filled tile's ground.

### (f80) A tile's press and its menu are answered through the app's own values

`stat-panel.json` takes `href`, `onSelect` and a `menu` of items with their own handlers. egui
answers in the frame it draws, so `StatPanel::href` opens the address with the context's
`open_url` (in the same tab, as a link), `StatPanel::selected` sets the app's `&mut bool` when the
tile is pressed, and `StatPanel::menu` takes the items and an `&mut Option<usize>` the chosen item's
place is written to, as `retry` already answers through an `&mut bool`; `show` still returns nothing
so a tile stays one line in a board. The whole tile is the one stop for the focus, named
"title: figure" as a link or a button, and the menu's button its own stop after it, opened by a
press or Arrow down. The contract could say that a renderer may answer a part's events through the
app's values rather than handlers.

## (f, continued) Following on a map

From closing sokkel-ui's `MapFollow` drift (against sokkel-design 5f6e6e0): the first move waits
for the map's size, and the end of a follow eases the map back.

### (f81) A follow eases back to what Fit frames, and a reader's own move is a drag, a wheel or a button

`map-follow.json` eases the map back, when the follow ends, to its `bounds` or else to its layers'
extent, unless the reader moved it meanwhile. egui's map layers carry no extent of their own, so
`MapView` eases back to what its Fit button frames: the bounds the app gave, else the markers', else
the areas'. A follow ends when the banner's button lets it go or when the app stops drawing
`MapFollow`, and the map counts as moved by the reader once a drag, the wheel or a zoom button has
moved it since the follow began; the follow's own camera moves do not count. The first move waits
until the map has been laid out once, so it lands on a frame of the map's real size. The contract
could say what a renderer eases back to where its layers report no extent.
## (f, continued) The board

From closing the board's cards, columns, lanes, locks and moves (against
sokkel-design 5f6e6e0).

### (f68) A finger drags a card at once

`board.json` (`rendererSpecific.sokkel-ui`) has a finger hold still a moment before a card lifts,
so a swipe across the board still scrolls it. egui hears a touch as a pointer and has no hold of
its own before a drag, so on a touch screen a card lifts as soon as the finger moves on it, and the
board scrolls by its scroll bars or from an empty part of a column. The contract could keep the hold
as sokkel-ui's, and say that a renderer whose drag starts at once lets the board scroll from
outside its cards.

### (f69) A move is said by the parts' names, not by a live region

The web's drag engine says each step of a drag to a screen reader through its live region (picked
up, over a place, dropped, put back). egui's AccessKit tree has no live region a part can speak
into, so the board names what a screen reader can reach instead: each card's control by its code or
title, its grip `Move {card}`, a column's grip `Move {column}` and a lane's fold button by
`collapse` or `expand`; the place a carried card would land is drawn, not said. The contract could
mark the spoken steps of a drag as sokkel-ui's.

Closed: egui's AccessKit node takes a liveness (`Live::Polite`), as the other parts' live regions
already use, so the board now says each step of a carry in a polite live region with the web's
`dragDrop.*` words (picked up, over a column, at a place among its own column's cards, dropped,
dropped at a place, put back, cancelled). Nothing is asked of the contract.

### (f70) A card carried from the keyboard steps by places, not by the pointer's geometry

On the web the arrows move a carried card's copy by a step and the engine finds the nearest place
under it. egui's board steps the place itself: Up and Down along the zone's places (before each
card, then its end), past its first or last to the open zone above or below, and Left and Right to
the nearest zone that way at the place level with the line; a locked zone is passed by, and a place
`can_drop` refuses shows no line and lets go back where it was. No copy follows the keyboard, the
card fading in its place and the line showing where it lands. The contract could describe the
keyboard's carry by the places it reaches rather than by the engine's step.

## (f, continued) The app's chrome: where egui draws what fits

From closing the shell's keys and panel strip and the side panel's options (against sokkel-design
5f6e6e0).

### (f53) The shell hears its keys after the page has drawn

`patterns/shell.json` binds `?` and the G sequences through a registry that screens add to while
they are mounted (`useShortcuts`), answered by one listener on the window. egui has no mounting and
no listener: the app hands `Shell::keys` its bindings each frame, the shell hears them once the
page has drawn (so a control that took a key for itself, a field or a list's arrows, has it first),
and the ids of those that ran come back in a list the app answers in the same frame. `?` and `/` are
heard as the character typed (egui's text event) and a letter by its key, so both work on a
Norwegian keyboard; "under an overlay" is egui's modal layer (a dialog, the palette), an open popup,
or the shell's own sheet and drawer. The contract could describe the bindings as data handed in
with ids answered back, leaving how they are dispatched to the renderer.

### (f54) The panel strip learns its tabs from the panel drawn unseen

`patterns/shell.json`'s `panelStrip` stands a `SidePanel`'s tabs at the foot below 768; the web's
panel, mounted all along, hands the shell its tabs. egui draws a panel only where the shell has room
for it, so while the sheet is down the shell draws it unseen where the sheet would stand, and the
strip reads the tabs it handed over. The strip first stands the frame after; that frame is laid out
again, so none shows the toggle first. A tab chosen in the strip reaches the panel's `active` on its
next pass. Every tab of the strip is a Tab stop, since egui has no roving tab index; the arrows,
Home and End move between them as the web's do. The contract could say the strip's tabs come from
the panel's tab data, as `side-panel.json` models them.

### (f55) A side panel's sizing reaches the shell's column a pass late

`side-panel.json` puts `minSize`, `maxSize`, `resizable`, `defaultSize` and `size` on the panel, but
egui's shell lays its column out before the panel in it is drawn. The panel hands its options to
the shell on each pass, the shell lays out with the last pass's, and a change has the frame laid
out again (as f4 and f14 do); a width the app holds, changed by the edge, reaches the app on the
next pass. Outside the shell, `SidePanel::side` places the panel in the room it is given at its own
width, its edge and resize edge on its inner side. Nothing for the contract to change, unless it
wants to say a renderer may read a panel's sizing before drawing it.

## (f, continued) The chart kinds along categories

From drawing sokkel-ui's `histogram`, `boxplot`, `waterfall`, `funnel`, `bullet`, `step`, `range`,
`fan`, `stream` and `dual` kinds with the painter (against sokkel-design 5f6e6e0), on shared axes in
the chart's look (`axis.rs`): the grid 4 in at the start and the foot and 10 at the end and the top,
the category axis' line in the border at zero, the lines across in the border 65% into the card.

### (f85) A stream's dates are placed by time, and written as the rows write them

`chart.json`'s stream is ECharts' theme river on a single axis, a time axis when every category is a
date: ECharts then picks its own ticks and writes them by level (a day's number, a month's name at
a month's start). egui places each date by its day along the axis, so uneven days keep their gaps,
and writes the labels as the rows give them, as many as fit 8 apart, a split line at each; the
river's edges are drawn smooth through each category by a monotone cubic rather than ECharts'
polygon smoothing. The spec could say a renderer may write a time axis' labels as its categories.

### (f86) `smooth` is a monotone cubic

`chart.json`'s `smooth` hands a range's, a fan's and a two-axis chart's lines to ECharts' own
smoothing, which can overshoot a figure between two points. egui draws a monotone cubic through each
run of points (flat at a turn), so a smoothed line never passes above or below the figures it joins;
a band's edges are smoothed alike. Asked for: the spec to name the curve, or to allow either.

### (f87) A chart's own words come from the catalog where the app left them in English

`chart.json` reads its words from `words` over the English defaults (`chart.*` in the messages).
egui's `ChartSpec::words` is a `ChartWords` with the English defaults, so each kind reads the words
the app set itself and, for every word still at its English default, the catalog installed on the
context (`ChartWords::resolved`): a box plot's figures, a waterfall's Rise, Fall, Change and Total, a
funnel's "of first", a bullet's Target, a fan's Median and Observed and a range's "to". The contract
could say a word the app gives always stands over the catalog's.

## (f, continued) Chart kinds drawn round a middle

From building sokkel-ui's `radar`, `rose`, `gauge` and `rings` kinds (against sokkel-design 5f6e6e0)
as `ChartKind`s in the charts add-on, drawn with the painter in `crates/charts/src/radial.rs`.

### (f82) The round kinds are painted as ECharts lays them out, and a half dial keeps within its box

The web draws these kinds with ECharts, which egui does not have, so each is painted from the same
numbers: a radar's spokes from the top counterclockwise at 68% of the room's half round a middle 52%
down, a rose's wedges from the top clockwise from 6% to 80% with 8% of each turn between them,
a gauge's five dials by the web's `GEOMETRY` and `PLACES`, rings 12 thick and 2 apart. Under the
pointer a radar emphasizes the polygon the pointer is inside (the topmost), a rose shades the
category's wedge, rings say the ring the pointer is on; the tooltip is the chart kinds' own. A rose's
category names that would lie over one already written are left out, as `hideOverlap` does. One
difference: the half dial's radius is 160% of the room's half, which overruns a box less than about
twice as wide as it is tall, so egui draws it smaller there to keep within the sides. The spec's
`dial`, `small`, `levels`, `round`, `rims`, `fill`, `dashed`, `steps` and `hidden` are `ChartSpec`
fields with builders of the same names (`rim` adds one). The contract could say that a half dial
fits its box.

### (f83) The nesting and flowing kinds are painted too, with three differences

sokkel-ui's `treemap`, `sunburst`, `sankey`, `calendar` and `parallel` kinds, as `ChartKind`s in
`crates/charts/src/flows.rs`, are painted from the numbers ECharts uses. The treemap kind lays out
and paints its boxes as `TreemapPanel` does (one painter, `paint_treemap`), a group `colors` names
taking that color at any depth. A sunburst's opened group is kept in egui's memory under the chart's
id, as the web keeps its root in state. A sankey lays its nodes out as ECharts does, in 32 rounds of
moving each toward the nodes it joins. Three differences:
1. A sunburst writes a slice's name along its ring only where it fits the slice (ECharts writes any
   slice of 18 degrees and lets a long name run over its edges).
2. A sankey's bands overlap their neighbours by half a point: egui fills a mesh without smoothing
   its edges, and bands that meet would leave hairlines of the card between them.
3. A calendar's cells stretch to the room rather than staying square.
`path` and `smooth` are `ChartSpec` fields with builders of the same names. The contract could say
that a sunburst's labels may be left out where they do not fit.

Since: the first is withdrawn, a sunburst naming every slice of 18 degrees or more as ECharts does,
a long name running over its edges. The third was never a difference: sokkel-ui's calendar sets
`cellSize: ['auto', 'auto']` with the box's four edges, and ECharts (6.1, `Calendar._update`)
divides the box's width by the columns and its height by the rows apart, so the web's cells stretch
to the room too, as egui's do. The contract's "square cells" reads the web wrongly.

## (f, continued) The composer's dictation, drops, media and touch

From closing the composer's gaps (against sokkel-design 5f6e6e0).

### (f71) Dictation is the app's, drawn from its state

`composer.json`'s `dictation` hands the composer a transcriber and the browser's own recognition,
which the web's `useDictation` runs: it asks for the microphone, records, meters the voice and turns
it into text. egui has no microphone, recorder or speech recognition, so `Composer::dictation`
draws a `Dictation` the app holds (`Idle`, `Recording` with the seconds, the words heard or the
voice's levels, `Transcribing`, `Failed` with `Refused`, `Missing` or `Failed`) and answers what is
asked of it in `ComposerResponse::dictation` (`Start` from the microphone, `Finish` from its check,
`Cancel` from the cancel in attach's place or Escape); the text the app's transcriber gives comes
back through `Composer::heard` and goes in at the caret as the web's `insertTranscript` puts it.
The level is the app's levels drawn as 32 bars in `primary`, as the web's bar visualizer draws the
stream. sokkel-tui reads it the same way (C37). The contract could describe dictation as state in
and asks out, leaving the recording to the app.

### (f72) Files are dropped on the window, and a paste carries none

`use-file-drop` washes the composer while files are dragged over its own element. egui hears files
over the window (`hovered_files`), without where the pointer is while a system drag is held, and a
drop is the window's (`dropped_files`). A composer with `attach` takes them while the pointer was
last within its box, or nowhere known: its edge `primary`, the 2 wide `primary/30` ring and
`words.drop` on `background/80`, and on the drop the files `accept` takes in
`ComposerResponse::dropped`, the rest in `refused` (`onAttach`, `onRefuse`). egui's clipboard holds
text alone, so a paste brings no files. The contract could say a native renderer takes a drop over
the window, and that a paste of files is the web's.

### (f73) A recording's sound and a video's frames are the app's

The web plays a recording in its chip through `AudioPlayer`'s own `<audio>`, and a video in a
dialog through `VideoPlayer`. egui plays neither: a recording's chip draws the player line (play,
the scrubber over its waveform, the times) from the `playing` and `position` the app gives
(`ComposerAttachment`), answering `play` and `seek`; a video's square shows its first frame from
`poster` (egui cannot read a video's frame) and opens the dialog at `lg` titled by the file with
Close, its body the app's (`Composer::video`). An image's square loads its `url` through egui's
image loaders. The contract could let a renderer take a player's state from the app.

### (f74) A touch screen is known by its first touch

On a touch screen Enter breaks the line and only Send sends, and the files' remove buttons always
show; the web reads `(pointer: coarse) and (hover: none)` once. egui has no such query: the composer
takes the screen for a touch screen once a touch has been seen, and keeps it for the app's run, so
before the first touch Enter still sends. The mention list draws each person's initials, since
egui's `MentionPerson` carries no picture. The contract could say a renderer may learn touch from
the first touch.

## (f, continued) The scene canvas's states and the rotate tool's rings

From closing the scene canvas's and the transform tools' gaps (against sokkel-design e0418b3).

### (f88) A scene that loads or fails is the app's to say

`scene-canvas.json`'s loading and failed states come from the web's engine: three.js is loaded by a
dynamic import, the spinner stands while it loads and the failed word with Try again where it did
not. egui's engine is compiled in and draws through egui-wgpu, so nothing loads inside the canvas
and nothing can fail to load. What can still load is the app's: its meshes, its scene from a file or
a server. `SceneCanvas::status` takes `SceneStatus::Loading` (the spinner over the scene, named by
the loading word) or `Failed` (the failed word and Try again in place of the scene, the bars not
drawn, the press answered as `SceneCanvasResponse::retry`), as sokkel-tui's canvas is told its
status. The contract could say the loading and the failed state are where the scene stands, the
engine's or the app's, and the failed word could name the scene rather than the engine ("The 3D
view could not be loaded.").

### (f89) The rotate tool's view ring and outline have no paint

`scene-canvas.json` paints the handles in the axis colors and the hot one in `warning`, which covers
the arrows, the planes, the boxes and the three rings. three.js's rotate gizmo draws two more: the
ring about the line of sight (`E`, yellow at a quarter) and the gray outline of the sphere the rings
lie on (`XYZE`, where a press turns the object freely). egui draws them now, the view ring in
`warning` at a quarter and the outline in `muted-foreground`, each in `warning` while hot, since no
token names them. The contract could name the two in `paints` (for instance `handles.view` and
`handles.outline`) so every renderer draws them alike.

## (f, continued) The dock layout's places, holds and windows

### (f90) A remembered layout follows the app's other windows, and a held tab lifts as it moves

`dock-layout.json`'s `id` keeps the layout in the browser's storage so that it "follows another
tab". A native app has no tabs of a browser; what it has is its own windows (egui's viewports),
which share egui's memory. `DockLayout::remember` keeps the layout in egui's persisted memory under
`dock-layout.<id>`, each window drawing it reads it again whenever it draws, and a change asks every
other window that draws it to draw again, so the others follow at once. Two running copies of the
app do not share it while they run: eframe writes its storage as the app saves and quits, and the
next start reads it. The contract could say that a native renderer follows its own windows, and
that two running copies of an app are not the browser's two tabs.

`dock-layout.json`'s dragging state is reached by "a finger held still on" a tab. egui hears a
finger as a pointer as well, so the part knows a finger by its touch and lets it drag only once it
has held still for 300 ms within 8 (a swipe sooner drags nothing), as the web's hold. A strip's
button lifts as the hold ends; a docked tab is egui_dock's, which starts its drag only as the
pointer moves, so a held tab lifts with the finger's first move after the hold rather than under a
finger still at rest. The contract could allow a held tab to lift with its first move.

Answered in sokkel-design ac60d13 (#466), decision 13: accepted, both. Where the drag engine starts
a drag only on a move, the hold still gates it and the tab lifts with the finger's first move after
it (`states.dragging`); a native renderer's remembered layout follows the app's own windows, and two
running copies of a native app read each other's at their next start (`options.id`). The dock
layout is recorded built.

## (f, continued) The markdown view's diagrams, parts and raw HTML

### (f91) A diagram is its source, as a code block

`markdown-view.json` draws a mermaid fence as the diagram, in the theme's colors, in a frame with a
toggle between diagram and source, a copy and an expand into a window. Mermaid lays a diagram out
with a browser's text measuring and SVG, and draws some twenty kinds of chart; egui has neither the
layout nor an engine that reads mermaid, and carrying one is far past what a renderer of the
contract should hold, as with TeX (f62). sokkel-egui's `Markdown` draws a mermaid fence as it draws
every fence: its source, a code block with its copy button. With nothing to toggle to, the toggle
and the expand are left out, as a fence that does not parse shows its source on the web. The
contract could let a renderer without a diagram engine draw a diagram as its source in a code block
with its copy, and say so under `rendererSpecific`, as it says the web's Mermaid.

Answered in sokkel-design ac60d13 (#466), decision 13: accepted. A renderer with no diagram engine
draws a mermaid fence as its source, a code block with its copy and no toggle or expand
(`anatomy.diagram`).

### (f92) A part in a sentence is drawn under its block

`markdown-view.json`'s `part` draws `<!-- part:ID -->` inside a sentence inline, on the sentence's
line. An egui galley holds glyphs only, as with an image inside a sentence (f63): a widget cannot
stand among its words. sokkel-egui's `Markdown::parts` draws a part whose marker stands on a line of
its own between blank lines in a block of its own, 12 above and below at the full width, as the
spec says, and a part whose marker stands in a sentence under the block that sentence is in (a
paragraph, a list item, a table), 12 below it, the sentence's words closing over the marker. The
contract could say that a renderer which cannot set a part in a line of text draws it under its
block.

Answered in sokkel-design ac60d13 (#466), decision 13: accepted. A renderer that cannot set a part
among a line's words draws one in a sentence under that sentence's block, 12 below it
(`anatomy.part`).

### (f93) Allowed HTML draws as markdown's looks, the rest as its words

`markdown-view.json`'s `allowHtml` reads raw HTML and sanitizes it (GitHub's schema), so the web
draws every element the sanitizer keeps: a table, a details element, a definition list, a
superscript. egui has no layout of HTML's own. sokkel-egui's `Markdown::allow_html` reads the tags
outside code and drops a script's or a style's content; the elements markdown has a look for draw
in it (`b` and `strong` bold, `i` and `em` italic, `del`, `s` and `strike` struck, `code`, `kbd`,
`samp` and `tt` as code, `a` with an `href` a link held to `linkSchemes`, `img` with a `src` an
image, `h1` to `h6` and `hr` at a line's start a heading and a rule, `li` in `ul` or `ol` a list
item, `br` a space), and every other element is its words alone; a line of tags alone parts the
blocks around it. Off, HTML is shown as typed, and a comment is never drawn, as the spec says. The
contract could let a renderer with no HTML layout draw allowed HTML so.

Answered in sokkel-design ac60d13 (#466), decision 13: accepted in part. A script and a style are
dropped with their content in every renderer, and an element markdown has no look for (sup, sub,
ins, q, details, dl, div, span and the like) is its words, a block element's a block of their own.
An element markdown does have a look for is drawn in it, since its words alone give a reader less:
besides the looks drawn here, `br` a line break (markdown's hard break, not a space), `blockquote` a
quote, `pre` a code block, `table` a table, an `input` checkbox a task's box and `mark` highlighted
(`options.allowHtml`). Until those are drawn the markdown view stays partial.

Drawn so in PR 132: `Markdown::allow_html` draws each of them in its look, a block element's
words a block of their own wherever its tags stand, and the markdown view is built.
