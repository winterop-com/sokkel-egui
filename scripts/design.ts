/**
 * The resolved tokens from sokkel-design, where they are made now (its `scripts/resolve.ts`, from
 * the sokkel-ui commit it pins): a clone of sokkel-design in .parity/sokkel-design, fetched from
 * GitHub on every run, and its `tokens/tokens.resolved.json` copied into the core crate, with the
 * JSON Schema 2020-12 meta-schema the contract ships (`vendor/json-schema-2020-12.json`) beside it,
 * which the code editor checks a schema document against.
 *
 *   bun scripts/design.ts            copy the resolved tokens in
 *   bun scripts/design.ts --check    fail when the copy is not sokkel-design's
 *
 *   SOKKEL_DESIGN_REF      the ref read: by default the commit this renderer stopped at
 *   SOKKEL_DESIGN_REMOTE   where to fetch from: the sokkel-design checkout's own origin by default
 *   SOKKEL_DESIGN_OFFLINE  set to skip the fetch and read the clone as it stands
 */
import { execFileSync } from 'node:child_process'
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'

const root = resolve(import.meta.dirname, '..')
const clone = join(root, '.parity', 'sokkel-design')
// where this deprecated renderer stopped: the contract goes on without it
const ref = process.env.SOKKEL_DESIGN_REF ?? '0cf5a8d4503d8c915723d4a916a273b58c8a1787'
// each file the contract ships that the core crate carries, and where it goes
const copies: [string, string][] = [
    [join('tokens', 'tokens.resolved.json'), join(root, 'crates', 'core', 'tokens', 'tokens.resolved.json')],
    [join('vendor', 'json-schema-2020-12.json'), join(root, 'crates', 'core', 'tokens', 'json-schema-2020-12.json')],
]
const git = (...args: string[]): string => execFileSync('git', ['-C', clone, ...args], { encoding: 'utf8' })

function remote(): string {
    if (process.env.SOKKEL_DESIGN_REMOTE) return process.env.SOKKEL_DESIGN_REMOTE
    const checkout = resolve(root, process.env.SOKKEL_DESIGN ?? '../sokkel-design')
    return execFileSync('git', ['-C', checkout, 'remote', 'get-url', 'origin'], { encoding: 'utf8' }).trim()
}

if (!existsSync(clone)) {
    mkdirSync(join(root, '.parity'), { recursive: true })
    execFileSync('git', ['clone', '-q', remote(), clone], { stdio: 'inherit' })
}
// read only: nothing is ever pushed from here
git('remote', 'set-url', '--push', 'origin', 'no-push')
if (!process.env.SOKKEL_DESIGN_OFFLINE) {
    try {
        git('fetch', '-q', 'origin', 'main')
    } catch {
        console.error('warning: could not fetch sokkel-design; reading the clone as it was last fetched')
    }
}
git('-c', 'advice.detachedHead=false', 'checkout', '-q', '--force', ref)
const head = git('rev-parse', '--short', 'HEAD').trim()
if (process.argv.includes('--check')) {
    let stale = false
    for (const [from, target] of copies) {
        const shipped = readFileSync(join(clone, from), 'utf8')
        if (!existsSync(target) || readFileSync(target, 'utf8') !== shipped) {
            console.error(`${target} is not sokkel-design's ${from} at ${ref} (${head}): run make tokens`)
            stale = true
        }
    }
    if (stale) process.exit(1)
    console.log(`the resolved tokens and the meta-schema are sokkel-design's at ${ref} (${head})`)
} else {
    for (const [from, target] of copies) writeFileSync(target, readFileSync(join(clone, from), 'utf8'))
    console.log(`copied the resolved tokens and the meta-schema from sokkel-design at ${ref} (${head})`)
}
