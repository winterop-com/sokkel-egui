/**
 * What the web's camera modules give for the inputs in `inputs.json`, as JSON on stdout: run by
 * `tests/web.rs` with bun from the repository's root, the zone UTC, against `.parity/sokkel-ui`.
 * `sim/world.ts`, `sim/zones.ts` and `format.ts` import nothing but types, so they run as they
 * are; `data.ts` runs on a stand-in for the shared backend's `collection`, which hands back the
 * seed it is given, the clock held at `now`.
 */
import { plugin } from 'bun'

const ROOT = new URL('../../../../.parity/sokkel-ui/examples/cameras/web/src/', import.meta.url).pathname
const inputs = JSON.parse(await Bun.file(new URL('inputs.json', import.meta.url).pathname).text())

Date.now = () => inputs.now

plugin({
    name: 'backend stand-in',
    setup(build) {
        build.module('tidevann-shared/backend', () => ({
            // the facts import the watch, which reads the backend through a hook it never calls here
            exports: {
                collection: (name: string, seed: () => unknown[]) => ({ name, rows: seed() }),
                useCollection: () => [],
            },
            loader: 'object',
        }))
    },
})

const world = await import(`${ROOT}sim/world.ts`)
const zones = await import(`${ROOT}sim/zones.ts`)
const format = await import(`${ROOT}format.ts`)
const data = await import(`${ROOT}data.ts`)
const facts = await import(`${ROOT}facts.tsx`)

const start = inputs.now / 1000
const times: number[] = inputs.steps.map((step: number) => start + step)

const out: Record<string, unknown> = {}

out.cameras = data.cameras.rows
out.zones = data.zones.rows

out.seen = Object.fromEntries(
    world.CAMERAS.map((camera: { id: string }) => [camera.id, times.map((t) => world.seenAt(camera.id, t))]),
)

const views = [world.HOME, { x: 1, y: 0, zoom: 1 }, { x: 0.8, y: 0.4, zoom: 2.5 }, { x: 0.2, y: 0.35, zoom: 2 }]
out.detections = Object.fromEntries(
    world.CAMERAS.map((camera: { id: string }) => [
        camera.id,
        views.map((view) => world.detectionsBetween(camera.id, view, start - 12, start + 12, 0.25)),
    ]),
)
out.counts = Object.fromEntries(
    world.CAMERAS.map((camera: { id: string }) => [
        camera.id,
        views.map((view) => times.map((t) => world.countAt(camera.id, view, t))),
    ]),
)

const asked = [
    { x: -1, y: -1, zoom: 0.5 },
    { x: 1.9, y: 0.9, zoom: 2 },
    { x: 0.3, y: 0.2, zoom: 9 },
    { x: 1.2, y: 0.1, zoom: 1.5 },
]
out.clamped = asked.map((view) => world.clampView(view))
out.pictured = views.map((view) => [world.toPicture(view, [1.1, 0.7]), world.toPanorama(view, [0.25, 0.75])])
out.daylight = times.map((t) => world.daylight(t))

out.hits = Object.fromEntries(
    world.CAMERAS.map((camera: { id: string }) => [
        camera.id,
        zones.hitsBetween(camera.id, data.zones.rows, start - 1800, start).map((hit: { zone: { id: string } }) => ({
            ...hit,
            zone: hit.zone.id,
        })),
    ]),
)
out.inside = [
    zones.inside([0.5, 0.5], [[0, 0], [1, 0], [1, 1], [0, 1]]),
    zones.inside([1.5, 0.5], [[0, 0], [1, 0], [1, 1], [0, 1]]),
    zones.inside([0.95, 0.9], data.zones.rows[2].points),
]

// each camera's facts at each time, as seeded and as if it sent: id, label and value
out.facts = Object.fromEntries(
    world.CAMERAS.map((spec: { id: string }) => {
        const row = data.cameras.rows.find((one: { id: string }) => one.id === spec.id)
        const said = (row: unknown, t: number) =>
            facts.factsOf(spec, row, t).map((fact: { id: string; label: string; value: string }) => ({
                id: fact.id,
                label: fact.label,
                value: fact.value,
            }))
        return [spec.id, times.map((t) => [said(row, t), said({ ...row, state: 'live' }, t)])]
    }),
)

out.format = {
    clock: times.map((t) => format.formatClock(t)),
    // a browser writes en-GB's day and time with a comma (30 Nov, 14:03), bun with "at"; the page is
    // drawn in a browser, so the browser's is the one held
    stamp: times.map((t) => format.formatStamp(t).replace(' at ', ', ')),
    ago: inputs.steps.map((step: number) => format.formatAgo(start - step, start)),
    offset: inputs.steps.map((step: number) => format.formatOffset(step)),
}

console.log(JSON.stringify(out))
