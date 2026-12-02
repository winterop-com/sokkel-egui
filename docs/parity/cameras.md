# Cameras: sokkel-ui's camera watch example in egui

sokkel-ui's cameras example (Tidevann's camera watch: a wall of live feeds, what the finder sees
boxed over each, zones that raise alerts, a camera turned and followed, and the last half hour
reviewed, on a simulated world), being ported one to one as `examples/cameras`, from the example
as sokkel-ui 0.38.3 shipped it (`c93845a4`, the commit contract 0.38.3 pins being `dccea09e`, the
same example). It began from 0.37.7 (`02189749`); what came between is the battery camera.

## Where it stands

- Stage 1, the data layer, is the web's to the value, checked in `tests/web.rs` against the web's
  own `sim/world.ts`, `sim/zones.ts`, `format.ts` and `data.ts` run under bun (`tests/web/dump.ts`;
  `data.ts` on a stand-in for the shared backend's `collection`): the six cameras and their
  presets, every mover each scene's seed makes and where it is at any second, what the finder sees
  in a view over a span and how sure it is, the views kept inside the panorama, the daylight, what
  each zone sees second by second, the seeded rows, and how times are written.
- The watch (`data::Watch`, the web's `watch.tsx`) is on the shared backend's held clock
  (`tidevann_shared::backend`): the rows heard a moment after each change, the zones watched once a
  second from where they were last watched, so opening raises the half hour before, the oldest
  alerts dropped past 300, a new critical alert told, and reconnecting, recording and taking a
  camera offline. `tests/watch.rs` holds it.
- Times are written in UTC, the zone the web's tests run in.
- Stage 2, the pictures (`sim::picture`): each scene painted at any second onto the painter, as the
  web's `drawPicture` draws it on a canvas, through the shared clips' `Canvas`: the sky, the water
  with its shore, swell and quay or the ground with its buildings (lit after dark), road and path,
  the vessels, vehicles and people farthest first, and the grain. `tests/pictures.rs` paints every
  scene by day and by night, zoomed to a preset and at the panorama's far end.
- Stage 3, the frame and the wall (`app`, `wall`): the rail, the trail, the bell with the inbox of
  the 30 latest alerts (a press marks one read, as does Mark all as read), the status line, a new
  critical alert told in the corner, the tour on a first visit, and the wall: every camera as a
  live player redrawn a few times a second, the count of what each sees, the one alerting ringed,
  the gate taken large with the finder's boxes, and narrowed to a place. `tests/screens.rs` draws
  them. Two fixes went into the core on the way: the rail names each entry as a tour target
  (`rail:<id>`), and the shell lays the rail's ground under the rail's foot cell whatever an app
  puts there.
- Stage 4, a camera's page (`camera`): its picture live and large with its zones and the finder's
  boxes over it, a box pressed and followed (the view coming in on it, the banner letting it go),
  Record, Stop recording, Take offline and Reconnect as its state allows; and the panel beside it:
  the camera turned while a direction or a zoom is held (a step every 40 ms of the clock, kept once
  let go), Home and the presets, what is known of it, and its zones drawn, picked, their corners
  moved, renamed, toned, narrowed to what they watch for and removed. With it came the rail's
  cameras with their states, the wall's Open and the tour's step on one camera.
  `tests/camera.rs` holds them. Four fixes went into the core: the player takes a layer the app
  lays on its picture that takes presses (`VideoPlayer::layer`, the web's pressable `picture`),
  and a live feed (`VideoPlayer::live`: Live in the position's place, no skips, play or speed, the
  controls kept up, a press not pausing it, with a story of its own as sokkel-ui's `Live`);
  `Empty` and `LiveMark` say their words to a screen reader. The wall's feeds are live too, so
  their Live and the player's title stand under the tile's own name, as the web's do. Held beside
  the web's wall and quay as shot at stage 4, the two differ by what is left out (Review, the
  search, the rail's other places, the account menu), the web's picture-in-picture button, and the
  gaps between the header, the segmented control and the wall, a few pixels tighter on the web.
- Stage 5a, the review (`review`, `cameras/<id>/review`): the recorded half hour back to the last
  whole minute (or to when recording began), its picture at the moment with the finder's boxes, a
  way back and on ten seconds, played at one, four or sixteen times on the app's clock and stopped
  at the end, the timeline of where each thing was seen (the alerted ones on the alerts' lane) that
  seeks, and each sighting as a tile cropped from its moment's picture that goes to it; a camera
  not recording says so, and leaving the review stops it. With it came Review on a camera that
  records, Live back, the trail through the camera, an alert opened from the inbox and the corner's
  Review going to its moment three seconds early. `tests/review.rs` holds them. One part of the
  core went public: `cut_corners`, which rounds the picture as the web's box with its overflow
  hidden. Held beside the web's review shot at the same size, the layout, spacing and every part
  agree to a few pixels; the web's sighting tiles are stills scaled up, the egui ones painted
  sharp.
- Stage 5b, the sightings (`sightings`, `#/sightings`, in the rail): what every recording camera's
  finder saw over its kept half hour, newest first, narrowed to one kind (the kind kept between
  visits), at most 120 tiles, each cropped from its moment's picture and ringed when it raised an
  alert; a tile pressed opens a small card with what is known of it, its tags (kept on the
  backend's marks, lower-cased, at most six, from the web's suggestions) and Review at its start,
  and Close or a second press shuts it. `tests/sightings.rs` holds them. One option went into the
  core: `Card::small`, the web's `size="sm"`, 12 in instead of 16, shown in the Card story. Held
  beside the web's sightings at the same size, header, filter and tiles agree to the pixel; the
  web's words ("Persons", "1 seconds") are kept as the web writes them.
- Stage 5c, the alerts (`alerts`, `#/alerts`, in the rail with the open ones counted): every alert
  the zones raised, newest first, the open ones, the critical or all, narrowed by what is typed
  (its zone, camera, kind and detection); a row opened is taken and goes to its moment, its Review
  (on the row while it is pointed at) marks it read and goes there, its Take takes it, and Take
  all takes every open one. `tests/alerts.rs` holds them. One part went into the core: a menu
  action marked `inline` (`MenuItem::inline`, the web's `DataAction.inline`) is also a button on
  a table's row shown while the row is pointed at, the end column wider for each, shown in the
  data table story's quick actions and held in `crates/core/tests/table_inline.rs`. Held beside the
  web's alerts at the same size, the header, filter, bar and rows agree, the columns within a
  few pixels; a stamp is now written as a browser writes `en-GB` ("30 Nov, 14:03"), not as bun
  does ("30 Nov at 14:03"), the web data check holding the browser's.
- Stage 5d, the battery camera, after sokkel-ui 0.38.3: Juniper yard runs on a battery and rests
  asleep from ten minutes before the watch opened, its last picture from then dimmed on the wall
  under View Juniper yard live (the camera wall's `wakeable`); woken from there or from Wake on its
  page it connects for two seconds, comes on live, and rests again two minutes later unless it was
  set recording. Each tile carries its camera's facts (`facts`): a battery camera's charge, running
  down through the day, and while a camera sends its signal and how far behind live it runs. A
  camera that sends nothing raises no alerts, so the yard's are gone, as on the web. `tests/web.rs`
  holds the seeded rows and every camera's facts at each time, as seeded and as if live, to the
  web's `facts.tsx` under bun; `tests/screens.rs` wakes the yard and lets it rest. Held beside the
  web's wall shot at the same size, the two agree but for the scene's hour.
- Stage 6a, the zones (`zones`, `#/zones`, in the rail): every zone on every camera, what it
  watches for, what it does (counts, warns or alerts) and how many alerts it raised; a row opened,
  or its Edit on its camera (on the row while it is pointed at), goes to its camera's page with the
  zone chosen so its corners can be moved, and Remove in its menu removes it. The table wears its
  bar, the rows counted and the Columns menu, as every web table that is not a list does.
  `tests/zones.rs` holds them. One fix went into the core: a rail entry's description grows its row
  by the label's and the description's own line heights from the text roles, as the rail's spec
  has it (`text.help`), where they were set at 22 and 20; at the normal text size each described
  entry is now 4 shorter, as on the web, in every example with a described rail. Held beside the
  web's zones at the same size, the rail, header, bar and rows agree, the columns within a few
  pixels.
- Stage 6b, the settings (`preferences`, `#/settings`, the rail's Settings and the account menu
  at its foot): a dialog over the page it was opened from, its section named by the address
  (`settings/appearance`, where the account menu's Appearance opens it). Finder sets how the boxes
  are drawn, the trails, the ids and the zones on the picture; Alerts whether a critical alert is
  told in the corner, and the tour again over the wall; Appearance the look, with the four themes
  the web carries. Reset to defaults puts back the section shown, and the settings are kept
  between visits. The tour waits while the dialog is open. `tests/settings.rs` holds them. One
  fix went into the core: the settings dialog's section list takes its rows' and group titles'
  line heights from the text roles (`text-sm`, `text-xs`), where they were set at 22 and 20, and
  stands its groups 16 apart; each section is now 2 shorter, as on the web, in every example's
  settings. Held beside the web's settings at the same size, the list agrees to a pixel and the
  rows to a few.
- Stage 6c, the palette (`palette`, the top bar's Search or Mod+K): the watch's own commands (the
  tour again, every open alert taken), the rail's places, a review for each camera that records,
  the look with the four themes the web carries, and the demo's data put back after the question,
  matched by terms as the web's `paletteFilter="terms"`. `tests/palette.rs` holds them. Held beside
  the web's palette at the same size (once the parity script ran a live page's clock on after each
  step, so what a step opens shows), the groups, their order and their rows agree to the pixel; the
  web's rows also say each place's description beside its label, the palette's meta, which egui
  does not draw yet. Two fixes went into the core from it: the palette's rows and group titles
  take their line heights from the text roles, and the rule between groups goes while a search is
  typed, as cmdk's.
- With the palette, every page and part of the web's example is ported. An address the port does not know yet leads nowhere.

## Next

1. Follow sokkel-ui's cameras example as it moves.
