import { execFileSync } from 'node:child_process'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const target = 'wasm32-unknown-unknown'
const output = resolve('apps/web/src/wasm')
const cargoHome = process.env.CARGO_TARGET_DIR || 'target'
const bin = resolve(cargoHome, target, 'release/algo_web.wasm')
const exec = (command, args) => execFileSync(command, args, { stdio: 'inherit' })
mkdirSync(output, { recursive: true })
exec('cargo', ['build', '--locked', '-p', 'algo-web', '--release', '--target', target])
exec('wasm-bindgen', [bin, '--target', 'web', '--out-dir', output, '--out-name', 'engine'])

// Generate the library from the actual Wasm artifact. The home route needs no Wasm.
const core = await import(pathToFileURL(resolve(output, 'engine.js')))
core.initSync({ module: readFileSync(resolve(output, 'engine_bg.wasm')) })
const lessons = core.lessons()
writeFileSync(resolve(output, 'catalog.json'), lessons)
console.log('Built', JSON.parse(lessons).length, 'lessons')
