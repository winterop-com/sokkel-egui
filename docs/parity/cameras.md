# Cameras: sokkel-ui's camera watch example in egui

sokkel-ui's cameras example (Tidevann's camera watch: a wall of live feeds, what the finder sees
boxed over each, zones that raise alerts, a camera turned and followed, and the last half hour
reviewed, on a simulated world), being ported one to one as `examples/cameras`, from the example
as sokkel-ui 0.37.7 shipped it (`02189749`; nothing in it has changed since).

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

## Next

1. The pictures: each scene painted at any second onto the painter, as the web's `drawPicture`
   draws it on a canvas, and the live feeds a few times a second.
2. The frame and the wall: the rail, the top bar with the bell and its inbox, the status line, the
   tour, and the wall of cameras with their counts.
3. A camera's page: the player with the finder's boxes and the zones over it, the camera control,
   following a detection, recording, and the panel beside the wall.
4. The review, the sightings and the alerts; then the zones page and Settings.
