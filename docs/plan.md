# Plan

sokkel-egui draws sokkel-ui's design system with egui: the same tokens and themes, its components
as egui widgets, and its example apps ported one to one. It began as a question, does egui wear the
design faithfully when both read one source, and the ported apps are the answer so far.

## Where the design system lives

sokkel-ui writes every token once, as CSS: `oklch()` colors, `var()` aliases, `color-mix()` blends,
`calc`/`max`/`clamp`, rem lengths, and themes layered over tidevann's base. A browser settles all of
this; a native renderer cannot read it.

**The contract is sokkel-design.** It resolves sokkel-ui's tokens at a pinned commit into plain
values (`tokens/tokens.resolved.json`: every theme in light and dark, colors as sRGB hex, lengths in
px, text roles, density levels, and the parts' resolved paints), checks its resolved colors against
Chromium's in its CI, and specifies each part as it landed in sokkel-ui, with a per-renderer state
(`renderers.sokkel-egui`: missing, partial or built). Its site is
[winterop-com.github.io/sokkel-design](https://winterop-com.github.io/sokkel-design/).

Here, `make tokens` copies that file into `crates/core/tokens/tokens.resolved.json` and
`make tokens-check` fails when the copy is not sokkel-design's. A token egui cannot read is a
question for sokkel-design, not a resolver of egui's own. The resolver that began in this repository
moved there; `docs/proposals/sokkel-ui-resolved-tokens.patch` is the first form of that idea.

The renderers stay idiomatic and the contract decides, the same shape as sokkel-api: one contract,
an implementation per language, a check between them. sokkel-tui, a terminal renderer, reads the same
contract.

## What was found

**The colors.** Resolved colors match Chromium's to within 1/255 across every theme and scheme. Wide
gamut colors (mostly code-syntax colors in the contrast and neon themes) are clipped to sRGB, as an
sRGB canvas clips them; on a P3 display the web draws those few more vividly.

**Typography maps exactly.** Every text role (size, line height, weight, tracking) is one
`TextRole::rich` call on the same variable IBM Plex Sans the web uses, its weight on the face's
`wght` axis; mono is sized by x-height, as `font-size-adjust` sizes it on the web.

**What egui does not have.**
- Container queries: the page inset's `cqi` clamp is read at its wide and narrow ends.
- CSS transitions: egui animates with `animate_bool`.
- The web's subpixel layout; text lands on whole pixels.
- Glyphs no installed face has: since egui 0.37 a missing glyph is an error, so a sign the text faces
  lack ("⌘") is drawn from Lucide.

**Accessibility.** Since egui 0.37 the tests fail any widget without a name a screen reader can
say, so every part names itself: by its label, its placeholder, or, for an empty cell, its column.

**Naming follows the contract.** Since sokkel-design e03a3da (#286) and 0ee7942 (#287): sizes on
the one scale (`ButtonSize::Md`, `ChipSize::Sm` and `Md`; `Button::square` for an icon alone, at
each size, as an icon button always is); a response's fields named for the contract's callbacks
(`value_change` for `onValueChange` on the composers and the code editor, `select` and
`open_change` for the emoji picker's `onSelect` and `onOpenChange`, `zones_change` for picture
zones' `onZonesChange`, `SeriesScopeAnswer::Select` for `onSelect`); and the agenda's day and the
repeat field's dates and lists in the catalog's en-US words (`Thursday, December 3`, `Every year on
December 3`, `March 3, 2027`, `Monday, Wednesday, and Friday`).

## What is built

| Path | What it holds |
|---|---|
| `crates/core` (`sokkel-egui`) | Tokens, themes and text roles, and the primitives: buttons, chips, filter chips, fields and inputs, selects, switches, menus, the command palette, dialogs and toasts, tables (sorting, columns, stacking on narrow screens, editing in place, paging, a toolbar and a foot), the filter bar and saved views, the app frame (rail, top bar, status line, page header), dashboards that are arranged by drag, stat tiles, timelines, calendars, markdown with its tables, the code editor, the video parts (the player, the detection overlay, video follow, camera wall, detection timeline and gallery, picture zones and camera control), the call parts, the emoji picker and the reaction bar, and more. |
| `crates/charts` (`sokkel-egui-charts`) | Every chart drawn with egui's painter, one engine as in sokkel-ui: lines (stacked, dashed, with bands and thresholds), bars, gauges, bar gauges, heatmaps, funnels, donuts, waterfalls and sparklines, and their dashboard panels. |
| `crates/maps` (`sokkel-egui-maps`) | Maps on walkers with OpenFreeMap's vector street map styled from the tokens: markers sized and colored by a scale, routes, legends, popups and the web's controls. |
| `crates/graph` (`sokkel-egui-graph`) | Graphs of node boxes and edges, laid out in ranks with routed edges. |
| `crates/dock` (`sokkel-egui-dock`) | sokkel-ui's `DockLayout`: panes on three sides around an editor's documents, each a pane-tabs strip, docked by egui_dock (one engine for the job) under the tokens, its layout plain data with the web's steps. |
| `crates/scene` (`sokkel-egui-scene`) | sokkel-ui's `@sokkel/scene` on wgpu, one engine as the web's three.js: the scene canvas (the web's primitives, meshes and groups, a token-colored grid, picking, orbit, pan and zoom, framing, playing), its move, rotate and scale handles with snapping in world or local space, the axis gizmo, the transform tools and space switch, and the viewport overlays. The app calls `install` with its wgpu render state once. |
| `crates/media` (`sokkel-egui-media`) | The music and video apps' parts: artwork drawn from a seed, media cards, the media bar and its queue, track lists, lyrics, transcripts, chapters, up next and the watch layout. |
| `crates/presentation` (`sokkel-egui-presentation`) | sokkel-ui's presentation package: the slide's 16:9 stage, always dark, its slide laid out at 1024 by 576 and scaled to fit; the slide layouts (title, steps, statement and figure, quote, comparison, picture, a free slide) with their kicker; the titles over a picture or a slide, the lower third and the chapter badge; and the deck that shows them, live with its keys, presenter view and progress line or timed by a narration's cues and captions, and the deck player that keeps the narration's clock while the app plays it. |
| `crates/dhis2` (`sokkel-egui-dhis2`) | DHIS2's expression languages (indicators, validation rules, predictors, program rules and program indicators) for the code editor. |
| `crates/fhir` (`sokkel-egui-fhir`) | The health-data standards' languages, FHIRPath and CQL, for the code editor. |
| `examples/tasks`, `runs`, `status`, `dashboard`, `metrics`, `analytics`, `records`, `notes`, `studio`, `models`, `dataviz`, `dhis2`, `fhir`, `music`, `podcast`, `video`, `cut`, `cameras` | sokkel-ui's examples ported one to one, each checked against the web's own screens (`docs/parity`). `examples/shared` holds what more than one of them uses, as sokkel-ui's `examples/shared` does. |
| `examples/logs`, `planner`, `storage` | Apps of egui's own, built only from the library's public parts (`docs/apps`). |
| `examples/storybook` | Every part in every theme, grouped as sokkel-ui's Storybook groups them. |

Every screen the tests record is kept as a snapshot and published in the site's gallery,
[winterop-com.github.io/sokkel-egui](https://winterop-com.github.io/sokkel-egui/).

## Next

1. Keep `renderers.sokkel-egui` true: each part's state is reported to sokkel-design as it is built,
   with what egui draws differently. The emoji picker and the reaction bar are the first such: egui
   lays text out a character at a time and shapes no emoji sequences, so the picker offers no skin
   tones or country flags. Its headings stick at the grid's top as it scrolls, and
   `EmojiPickerPopover` holds it in a popover from a trigger (the message composer's emoji button
   and the reaction bar's more button open it).
2. Follow sokkel-ui past 0.38.12, the contract sokkel-design pins now, as its contract moves:
   `make tokens` takes each new contract, and a part whose paints or states move is drawn from them
   in the same change.
