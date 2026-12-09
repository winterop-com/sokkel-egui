# Third-party notices

- IBM Plex Sans (variable, Latin and Latin Extended subsets as `@fontsource-variable/ibm-plex-sans`
  ships them, converted from WOFF2 to TTF), IBM Plex Mono Regular, and IBM Plex Mono Medium and SemiBold
  (Latin, as `@fontsource/ibm-plex-mono` 5.3.0 ships its 500 and 600, converted from WOFF2 to TTF), Copyright 2019 IBM Corp.,
  under the SIL Open Font License 1.1: `crates/core/assets/fonts/IBMPlexSans-OFL.txt` and
  `IBMPlexMono-OFL.txt`.
- Noto Emoji (monochrome), Copyright 2013 Google LLC, under the SIL Open Font License 1.1, and the
  emoji icon font (MIT), through egui's `monochrome_emoji_fonts` (`epaint_default_fonts`): the
  emoji a reaction is drawn with, behind the text faces.
- The emoji list the emoji picker carries (`crates/core/data/emoji-en.json`, as sokkel-ui carries
  it) is the English names, keywords, groups and skin tones of `emojibase-data` (version 18.0.0),
  trimmed by sokkel-ui's `scripts/emoji-data.ts`: Copyright (c) 2017-2019 Miles Johnson, under the
  MIT license. The data is derived from the Unicode emoji data files and the Unicode CLDR
  annotations, Copyright (c) 1991-2026 Unicode, Inc., under the Unicode License v3
  (https://www.unicode.org/license.txt).
- Lucide icons, through the `lucide-icons` crate and the icon font it ships (MIT and ISC,
  Copyright Lucide Contributors and Cole Bemis), the same set sokkel-ui draws with lucide-react.
- The basemap previews in `crates/maps/assets/previews/`, as sokkel-ui-maps ships them: the light
  and dark street maps from OpenFreeMap (© OpenMapTiles, © OpenStreetMap contributors, under the
  Open Database License), and the satellite from NASA's Blue Marble (public domain).
- The regions in `examples/records/data/regions.json`: Liberia's counties from Natural Earth's
  1:10m Admin 1 (v5.1.2), public domain, as sokkel-ui's examples carry them. The sites in
  `places.json` are generated.
- cmdk 1.1.1's command score (`command-score.ts`), Copyright (c) 2022 Paco Coursey, under the MIT
  license: ported to Rust as `command_score` in `crates/core/src/widgets/menu.rs`, the matching the
  command palette ranks its commands by, as sokkel-ui's palette carries it.
- d3-force 3.0.1 and d3-quadtree 3.0.2, Copyright 2010-2026 Mike Bostock, under the ISC license:
  ported to Rust in `crates/graph/src/force.rs` (the simulation, its link, many-body, collide and
  centering forces, its seeded random source, and the quadtree they search), the force layout
  sokkel-ui-graph's `NetworkGraph` runs on.
- The JSON Schema 2020-12 meta-schema in `crates/core/src/widgets/json_schema_2020_12.json`, as
  sokkel-ui's `json-schema.ts` flattens it (its seven vocabulary meta-schemas merged into one
  object, every reference inside it), Copyright (c) 2022 JSON Schema Specification Authors, under
  the BSD 3-Clause License.
- egui_dock 0.23.0, Copyright (c) 2022 Adam Gąsior, under the MIT license: the crate
  `sokkel-egui-dock` (`crates/dock`) docks a dock layout's panes on it (its tab dragging between
  panes and its resizable edges), drawn under the tokens.
